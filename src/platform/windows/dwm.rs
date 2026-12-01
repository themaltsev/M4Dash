//! Windows DWM (Desktop Window Manager) integration.
//!
//! Provides Acrylic/Mica backdrop, glass effects, and window frame extension.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmGetWindowAttribute, DwmSetWindowAttribute,
    DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWM_WINDOW_CORNER_PREFERENCE_ROUND,
};
use windows::Win32::Graphics::Gdi::HMONITOR;
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_LAYERED, WS_EX_NOREDIRECTIONBITMAP,
};

/// Set DWM backdrop type.
pub fn set_backdrop(hwnd: HWND, backdrop_type: &str) -> Result<(), String> {
    let backdrop: u32 = match backdrop_type {
        "none" => 0,
        "glass" => 1,
        "acrylic" => 2,
        "mica" => 3,
        "tabbed" => 4,
        "fullscreenblur" => 5,
        _ => 0,
    };

    unsafe {
        let result = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &backdrop as *const u32 as *const _,
            std::mem::size_of::<u32>() as u32,
        );
        if result.is_err() {
            return Err(format!("DwmSetWindowAttribute failed: {:?}", result));
        }
    }
    Ok(())
}

/// Extend frame into client area (glass effect).
pub fn extend_frame(hwnd: HWND, margin: i32) -> Result<(), String> {
    let margin_struct = windows::Win32::Graphics::Dwm::MARGINS {
        cxLeftWidth: margin,
        cxRightWidth: margin,
        cyTopHeight: margin,
        cyBottomHeight: margin,
    };

    unsafe {
        let result = DwmExtendFrameIntoClientArea(hwnd, &margin_struct);
        if result.is_err() {
            return Err(format!("DwmExtendFrameIntoClientArea failed: {:?}", result));
        }
    }
    Ok(())
}

/// Set window corner preference (rounded corners).
pub fn set_rounded_corners(hwnd: HWND) -> Result<(), String> {
    unsafe {
        let result = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &DWM_WINDOW_CORNER_PREFERENCE_ROUND as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );
        if result.is_err() {
            return Err(format!("DwmSetWindowAttribute failed: {:?}", result));
        }
    }
    Ok(())
}

/// Get monitor info for a window.
pub fn get_monitor_info(hwnd: HWND) -> Result<(i32, i32, i32, i32), String> {
    unsafe {
        let monitor = windows::Win32::UI::WindowsAndMessaging::MonitorFromWindow(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::MONITOR_DEFAULTTONEAREST,
        );
        if monitor.is_invalid() {
            return Err("No monitor found".into());
        }

        let mut monitor_info = windows::Win32::Graphics::Gdi::MONITORINFO {
            cbSize: std::mem::size_of::<windows::Win32::Graphics::Gdi::MONITORINFO>() as u32,
            ..Default::default()
        };

        let result = windows::Win32::UI::WindowsAndMessaging::GetMonitorInfoW(
            monitor,
            &mut monitor_info,
        );
        if result.is_err() {
            return Err("GetMonitorInfoW failed".into());
        }

        Ok((
            monitor_info.rcMonitor.left,
            monitor_info.rcMonitor.top,
            monitor_info.rcMonitor.right,
            monitor_info.rcMonitor.bottom,
        ))
    }
}

/// Check if DWM is available.
pub fn is_dwm_available() -> bool {
    // Check Windows version (DWM requires Win7+)
    let version = windows::Win32::System::SystemInformation::GetVersionExW();
    version.dwMajorVersion >= 6
}
