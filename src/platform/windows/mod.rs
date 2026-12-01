//! Windows platform adapter.
//!
//! Provides:
//! - Hardware sensor collection (NVML, WMI, registry)
//! - Taskbar overlay (Shell_TrayWnd child)
//! - System tray (tray-icon crate)
//! - Startup/autostart (HKCU Run)
//! - Single-instance mutex
//! - Elevation (ShellExecuteW runas)
//! - DWM Acrylic/Mica backdrop
//! - Native window handle (raw-window-handle)

pub mod sensors;
pub mod taskbar;
pub mod tray;
pub mod startup;
pub mod single_instance;
pub mod elevation;
pub mod dwm;
