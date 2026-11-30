//! Per-user Windows logon setting for the portable build.
use anyhow::{Context, Result};
use std::{iter::once, path::PathBuf};
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::ERROR_FILE_NOT_FOUND,
        System::Registry::{
            RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
            HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ,
        },
    },
};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "M4Dash";
// Installs created before the M4Dash rename registered under this value name;
// it is migrated (removed) whenever the autostart setting is written.
const LEGACY_VALUE_NAME: &str = "M4PCMonitor";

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

fn delete_value(key: HKEY, name: &str) -> Result<()> {
    let value_name = wide(name);
    let status = unsafe { RegDeleteValueW(key, PCWSTR(value_name.as_ptr())) };
    if status == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        status.ok().context("cannot remove M4Dash sign-in entry")
    }
}

pub fn is_enabled() -> bool {
    value_exists(VALUE_NAME) || value_exists(LEGACY_VALUE_NAME)
}

pub fn set_enabled(enabled: bool) -> Result<()> {
    let Some(key) = open_run_key(KEY_SET_VALUE) else {
        anyhow::bail!("cannot open current-user Run registry key");
    };

    let result = (|| {
        // Drop the pre-rename entry regardless of the requested state so old
        // installs cannot start twice or keep a stale command line.
        delete_value(key, LEGACY_VALUE_NAME)?;
        if enabled {
            let current_executable: PathBuf =
                std::env::current_exe().context("cannot locate portable executable")?;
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
            // Autostart always goes through the background flag: sign-in must not
            // open the GUI. Manual launches (desktop shortcut) carry no flag and
            // therefore show the window.
            let command = format!("\"{}\" --background", executable.display());
            let mut data: Vec<u16> = command.encode_utf16().collect();
            data.push(0);
            let bytes =
                unsafe { std::slice::from_raw_parts(data.as_ptr().cast::<u8>(), data.len() * 2) };
            let value_name = wide(VALUE_NAME);
            unsafe { RegSetValueExW(key, PCWSTR(value_name.as_ptr()), None, REG_SZ, Some(bytes)) }
                .ok()
                .context("cannot enable M4Dash at sign-in")
        } else {
            delete_value(key, VALUE_NAME)
        }
    })();
    let _ = unsafe { RegCloseKey(key) };
    result
}
