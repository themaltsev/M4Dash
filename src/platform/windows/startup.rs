//! Windows startup/autostart.
//!
//! Uses HKCU\Software\Microsoft\Windows\CurrentVersion\Run registry key.

use std::sync::atomic::AtomicBool;

/// Enable autostart.
pub fn enable_autostart() -> Result<(), String> {
    use windows::Win32::Foundation::HKEY_CURRENT_USER;
    use windows::Win32::Storage::FileSystem::RegSetValueExW;
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;

    let key_path = r"Software\Microsoft\Windows\CurrentVersion\Run";
    let value_name = "M4Dash";

    // TODO: Open registry key and set value
    // Uses RegOpenKeyExW + RegSetValueExW
    Ok(())
}

/// Disable autostart.
pub fn disable_autostart() -> Result<(), String> {
    // TODO: Delete registry value
    Ok(())
}

/// Check if autostart is enabled.
pub fn is_autostart_enabled() -> bool {
    // TODO: Check registry value
    false
}

/// Single-instance mutex (prevents multiple M4Dash instances).
pub fn create_single_instance() -> Result<(), String> {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::{CreateMutexW, OpenMutexW, WaitForSingleObject};
    use windows::Win32::System::Threading::{INFINITE, MUTEX_ALL_ACCESS};

    let mutex_name = "M4Dash-SingleInstance";
    let existing = unsafe {
        OpenMutexW(MUTEX_ALL_ACCESS, false, &mutex_name.encode_utf16().collect::<Vec<_>>())
    };

    if existing.is_ok() {
        return Err("M4Dash is already running".into());
    }

    let mutex = unsafe {
        CreateMutexW(None, true, &mutex_name.encode_utf16().collect::<Vec<_>>())
    };

    if mutex.is_err() {
        return Err("Failed to create single-instance mutex".into());
    }

    Ok(())
}

/// Elevation (run as admin).
pub fn request_elevation() -> Result<(), String> {
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;

    // TODO: ShellExecuteW with "runas" verb
    Ok(())
}
