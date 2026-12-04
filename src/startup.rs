//! Per-user Windows logon task for the elevated monitor process.
use anyhow::{Context, Result};
use std::{
    iter::once,
    path::{Path, PathBuf},
    process::Command,
};
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::ERROR_FILE_NOT_FOUND,
        System::Registry::{
            RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER,
            KEY_QUERY_VALUE, KEY_SET_VALUE,
        },
    },
};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "M4Dash";
const LEGACY_VALUE_NAME: &str = "M4PCMonitor";

const TASK_ENABLED_SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
$task = Get-ScheduledTask -TaskName 'M4Dash Logon' -TaskPath '\' -ErrorAction SilentlyContinue
if ($null -ne $task -and $task.State -ne 'Disabled') { exit 0 }
exit 1
"#;

const REGISTER_TASK_SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
$exe = $env:M4DASH_AUTOSTART_EXE
$workingDirectory = Split-Path -LiteralPath $exe -Parent
$action = New-ScheduledTaskAction -Execute $exe -Argument '--background' -WorkingDirectory $workingDirectory
$principal = New-ScheduledTaskPrincipal -UserId ([Security.Principal.WindowsIdentity]::GetCurrent().Name) -LogonType Interactive -RunLevel Highest
$settings = New-ScheduledTaskSettingsSet -MultipleInstances IgnoreNew -ExecutionTimeLimit ([TimeSpan]::Zero)
Register-ScheduledTask -TaskName 'M4Dash Logon' -TaskPath '\' -Action $action -Principal $principal -Settings $settings -Force | Out-Null
"#;

const UNREGISTER_TASK_SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
$task = Get-ScheduledTask -TaskName 'M4Dash Logon' -TaskPath '\' -ErrorAction SilentlyContinue
if ($null -ne $task) { Unregister-ScheduledTask -InputObject $task -Confirm:$false }
"#;

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(once(0)).collect()
}

fn open_run_key(access: windows::Win32::System::Registry::REG_SAM_FLAGS) -> Option<HKEY> {
    let key_name = wide(RUN_KEY);
    let mut key = HKEY::default();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(key_name.as_ptr()),
            None,
            access,
            &mut key,
        )
    };
    status.is_ok().then_some(key)
}

fn value_exists(name: &str) -> bool {
    let Some(key) = open_run_key(KEY_QUERY_VALUE) else {
        return false;
    };
    let value_name = wide(name);
    let mut size = 0u32;
    let query = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(value_name.as_ptr()),
            None,
            None,
            None,
            Some(&mut size),
        )
    };
    let _ = unsafe { RegCloseKey(key) };
    query.is_ok()
}

fn run_entry_exists() -> bool {
    value_exists(VALUE_NAME) || value_exists(LEGACY_VALUE_NAME)
}

fn delete_value(key: HKEY, name: &str) -> Result<()> {
    let value_name = wide(name);
    let status = unsafe { RegDeleteValueW(key, PCWSTR(value_name.as_ptr())) };
    if status == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        status
            .ok()
            .context("cannot remove old M4Dash sign-in entry")
    }
}

fn remove_run_entries() -> Result<()> {
    if !run_entry_exists() {
        return Ok(());
    }
    let Some(key) = open_run_key(KEY_SET_VALUE) else {
        anyhow::bail!("cannot open current-user Run registry key to remove the old startup entry");
    };
    let result = delete_value(key, VALUE_NAME).and_then(|()| delete_value(key, LEGACY_VALUE_NAME));
    let _ = unsafe { RegCloseKey(key) };
    result
}

fn scheduled_task_enabled() -> bool {
    powershell(TASK_ENABLED_SCRIPT, None).is_ok()
}

fn powershell(script: &str, executable: Option<&Path>) -> Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let mut command = Command::new("powershell.exe");
    command
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .creation_flags(CREATE_NO_WINDOW);
    if let Some(executable) = executable {
        command.env("M4DASH_AUTOSTART_EXE", executable);
    }
    let output = command
        .output()
        .context("cannot start Windows Task Scheduler command")?;
    if !output.status.success() {
        anyhow::bail!("Windows Task Scheduler command failed ({})", output.status);
    }
    Ok(())
}

fn autostart_executable() -> Result<PathBuf> {
    let current_executable = std::env::current_exe().context("cannot locate M4Dash executable")?;
    let executable = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|local_app_data| {
            let legacy = local_app_data.join("Programs").join("M4 PC Monitor");
            if current_executable.parent().is_some_and(|parent| {
                parent
                    .to_string_lossy()
                    .eq_ignore_ascii_case(&legacy.to_string_lossy())
            }) {
                local_app_data.join("Programs").join("M4Dash.exe")
            } else {
                current_executable.clone()
            }
        })
        .unwrap_or(current_executable);
    Ok(executable)
}

pub fn is_enabled() -> bool {
    scheduled_task_enabled() || run_entry_exists()
}

/// Convert an existing Run-key startup entry into a silent elevated logon task.
/// Called once the app has its required administrator token.
pub fn migrate_run_entry() -> Result<()> {
    if run_entry_exists() {
        set_enabled(true)?;
    }
    Ok(())
}

pub fn set_enabled(enabled: bool) -> Result<()> {
    if enabled {
        let executable = autostart_executable()?;
        powershell(REGISTER_TASK_SCRIPT, Some(&executable))
            .context("cannot register elevated M4Dash sign-in task")?;
    } else {
        powershell(UNREGISTER_TASK_SCRIPT, None).context("cannot remove M4Dash sign-in task")?;
    }
    remove_run_entries()
}
