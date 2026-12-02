#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
#[cfg(windows)]
mod desktop;
mod hardware;
mod i18n;
mod llm;
#[cfg(windows)]
mod startup;
#[cfg(windows)]
mod taskbar;
mod updater;
mod web;

#[cfg(windows)]
use anyhow::Result;
#[cfg(windows)]
use std::sync::{atomic::AtomicBool, Arc, RwLock};

#[cfg(windows)]
fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env().add_directive("M4Dash=info".parse()?),
        )
        .with_target(false)
        .init();

    // Only Windows logon startup passes --background. A normal manual launch
    // always opens the settings window, regardless of the autostart checkbox.
    let launch_in_background = std::env::args_os().any(|arg| arg == "--background");
    let settings = config::Settings::load()?;
    let (instance_mutex, already_running) = single_instance_mutex()?;
    if already_running {
        if !launch_in_background {
            activate_existing_window();
        }
        let _ = unsafe { windows::Win32::Foundation::CloseHandle(instance_mutex) };
        return Ok(());
    }

    // LibreHardwareMonitor requires an elevated process for Ryzen and board sensors.
    // The initial process releases its singleton before asking Windows for elevation.
    if !unsafe { windows::Win32::UI::Shell::IsUserAnAdmin() }.as_bool() {
        use std::os::windows::ffi::OsStrExt;
        use windows::{
            core::PCWSTR,
            Win32::UI::{
                Shell::ShellExecuteW,
                WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL},
            },
        };
        let exe: Vec<u16> = std::env::current_exe()?
            .as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect();
        let operation: Vec<u16> = "runas\0".encode_utf16().collect();
        let parameters: Vec<u16> = if launch_in_background {
            "--background\0".encode_utf16().collect()
        } else {
            vec![0]
        };
        let _ = unsafe { windows::Win32::Foundation::CloseHandle(instance_mutex) };
        let show_command = if launch_in_background {
            SW_HIDE
        } else {
            SW_SHOWNORMAL
        };
        let result = unsafe {
            ShellExecuteW(
                None,
                PCWSTR(operation.as_ptr()),
                PCWSTR(exe.as_ptr()),
                PCWSTR(parameters.as_ptr()),
                PCWSTR::null(),
                show_command,
            )
        };
        if result.0 as isize > 32 {
            return Ok(());
        }
        anyhow::bail!("Windows elevation was not granted; CPU temperature sensors require administrator access");
    }

    let snapshot = Arc::new(RwLock::new(hardware::Snapshot::default()));
    let extra = Arc::new(RwLock::new(hardware::ExtraSnapshot::default()));
    let llm_state = Arc::new(RwLock::new(llm::LlmSnapshot::default()));
    let llm_settings = Arc::new(RwLock::new(settings.clone()));
    let shutdown = Arc::new(AtomicBool::new(false));
    let (event_tx, _event_rx) = web::api::new_event_channel();
    let api_state = web::api::new_state(
        snapshot.clone(),
        extra.clone(),
        llm_state.clone(),
        llm_settings.clone(),
        event_tx.clone(),
    )
    .map_err(anyhow::Error::msg)?;
    let local_address = web::api::launch_server(api_state).map_err(anyhow::Error::msg)?;
    tracing::info!("M4Dash local frontend/API listening at http://{local_address}");
    hardware::start(
        snapshot.clone(),
        extra.clone(),
        llm_settings.clone(),
        shutdown.clone(),
        Some(event_tx.clone()),
    );
    llm::start(llm_state.clone(), llm_settings.clone(), Some(event_tx));
    updater::start_check();
    taskbar::start_webview_refresher(
        llm_settings.clone(),
        snapshot.clone(),
        extra.clone(),
        llm_state.clone(),
        shutdown.clone(),
    );

    let result = desktop::run(local_address, launch_in_background, shutdown);
    let _ = unsafe { windows::Win32::Foundation::CloseHandle(instance_mutex) };
    result
}

#[cfg(windows)]
fn single_instance_mutex() -> Result<(windows::Win32::Foundation::HANDLE, bool)> {
    use windows::{
        core::PCWSTR,
        Win32::{
            Foundation::{GetLastError, ERROR_ALREADY_EXISTS},
            System::Threading::CreateMutexW,
        },
    };
    let name: Vec<u16> = "Local\\M4Dash\0".encode_utf16().collect();
    let handle = unsafe { CreateMutexW(None, false, PCWSTR(name.as_ptr()))? };
    let already_running = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    Ok((handle, already_running))
}

#[cfg(windows)]
fn activate_existing_window() {
    use windows::{
        core::PCWSTR,
        Win32::UI::WindowsAndMessaging::{
            FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE,
        },
    };
    let title: Vec<u16> = "M4Dash\0".encode_utf16().collect();
    if let Ok(window) = unsafe { FindWindowW(PCWSTR::null(), PCWSTR(title.as_ptr())) } {
        unsafe {
            let _ = ShowWindow(window, SW_RESTORE);
            let _ = SetForegroundWindow(window);
        }
    }
}

#[cfg(not(windows))]
fn main() {
    println!("M4Dash is a Windows-only application.");
}
