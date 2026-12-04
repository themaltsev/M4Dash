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
            request_show_existing_window();
        }
        let _ = unsafe { windows::Win32::Foundation::CloseHandle(instance_mutex) };
        return Ok(());
    }
    // Create the activation event before any slow startup work. A shortcut
    // launch while hidden signals the existing process instead of starting a
    // second UI or interfering with update/install state.
    let show_gui_event = create_show_gui_event()?;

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

    if let Err(error) = startup::migrate_run_entry() {
        tracing::error!("Could not migrate M4Dash sign-in launch to Task Scheduler: {error:#}");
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
    if settings.check_updates_on_start {
        updater::start_check();
    }
    taskbar::start_webview_refresher(
        llm_settings.clone(),
        snapshot.clone(),
        extra.clone(),
        llm_state.clone(),
        shutdown.clone(),
    );

    let result = desktop::run(
        local_address,
        launch_in_background,
        shutdown,
        show_gui_event,
    );
    let _ = unsafe { windows::Win32::Foundation::CloseHandle(show_gui_event) };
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
fn show_gui_event_name() -> Vec<u16> {
    "Local\\M4DashShowGui\0".encode_utf16().collect()
}

#[cfg(windows)]
fn create_show_gui_event() -> Result<windows::Win32::Foundation::HANDLE> {
    use windows::{core::PCWSTR, Win32::System::Threading::CreateEventW};
    let name = show_gui_event_name();
    unsafe { CreateEventW(None, true, false, PCWSTR(name.as_ptr())) }.map_err(Into::into)
}

#[cfg(windows)]
fn request_show_existing_window() {
    use windows::{
        core::PCWSTR,
        Win32::{
            Foundation::CloseHandle,
            System::Threading::{OpenEventW, SetEvent, EVENT_MODIFY_STATE},
        },
    };
    let name = show_gui_event_name();
    if let Ok(event) = unsafe { OpenEventW(EVENT_MODIFY_STATE, false, PCWSTR(name.as_ptr())) } {
        unsafe {
            let _ = SetEvent(event);
            let _ = CloseHandle(event);
        }
    }
    activate_existing_window();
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
