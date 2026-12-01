//! Windows elevation (run as admin).
//!
//! Uses ShellExecuteW with "runas" verb to request UAC elevation.

use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOW;

/// Request elevation via ShellExecuteW "runas" verb.
pub fn request_elevation() -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("Failed to get current exe path: {}", e))?;

    let exe_wide: Vec<u16> = exe
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    let verb_wide: Vec<u16> = "runas"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    let result = unsafe {
        ShellExecuteW(
            None,
            &verb_wide,
            &exe_wide,
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOW,
        )
    };

    if result.0 as isize <= 32 {
        return Err(format!("ShellExecuteW failed with code {}", result.0));
    }

    Ok(())
}
