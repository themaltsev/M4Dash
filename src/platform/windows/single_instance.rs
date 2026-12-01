//! Windows single-instance mutex.
//!
//! Prevents multiple M4Dash instances from running simultaneously.

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{CreateMutexW, OpenMutexW, WaitForSingleObject};
use windows::Win32::System::Threading::{INFINITE, MUTEX_ALL_ACCESS};

/// Create a single-instance mutex.
/// Returns Ok(()) if this is the first instance, Err if another instance is running.
pub fn create_single_instance() -> Result<(), String> {
    let mutex_name = "M4Dash-SingleInstance";

    let existing = unsafe {
        OpenMutexW(
            MUTEX_ALL_ACCESS,
            false,
            &mutex_name.encode_utf16().collect::<Vec<_>>(),
        )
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
