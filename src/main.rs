#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
mod config;
mod core;
mod hardware;
mod i18n;
mod llm;
#[cfg(windows)]
mod platform;
#[cfg(windows)]
mod startup;
#[cfg(windows)]
mod taskbar;
#[cfg(windows)]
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
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("M4Dash=info".parse()?),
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
    hardware::start(
        snapshot.clone(),
        extra.clone(),
        settings.clone(),
        shutdown.clone(),
        Some(api_state.event_tx.clone()),
    );
    llm::start(llm_state.clone(), llm_settings.clone(), Some(api_state.event_tx.clone()));

    // Start Axum HTTP API + SSE server for the Nuxt 4 web frontend.
    let (event_tx, _event_rx) = web::api::new_event_channel();
    let api_state = web::api::AppState {
        snapshot: snapshot.clone(),
        extra: extra.clone(),
        llm_snapshot: llm_state.clone(),
        settings: llm_settings.clone(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        platform: std::env::consts::OS.to_string(),
        capabilities: crate::core::sensors::Capabilities::default(),
        event_tx,
    };
    let api_state = Arc::new(api_state);
    let api_state_clone = api_state.clone();
    tokio::spawn(async move {
        if let Err(e) = web::api::start_server(api_state_clone).await {
            tracing::error!("Axum server failed: {e}");
        }
    });

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("M4Dash")
            .with_visible(!launch_in_background)
            .with_active(!launch_in_background)
            .with_inner_size([900.0, 640.0])
            .with_min_inner_size([760.0, 520.0])
            .with_icon(std::sync::Arc::new(app::icon_data()))
            .with_transparent(true),
        ..Default::default()
    };
    let result = eframe::run_native(
        "M4Dash",
        options,
        Box::new(move |_cc| {
            Ok(Box::new(app::MonitorApp::new(
                settings,
                snapshot,
                extra,
                llm_state,
                llm_settings,
                shutdown,
                launch_in_background,
            )))
        }),
    )
    .map_err(|e| anyhow::anyhow!(e.to_string()));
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
