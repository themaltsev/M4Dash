//! Platform-specific adapters.
//!
//! Each platform module provides:
//! - Hardware sensor collection (replaces sysinfo/nvml calls)
//! - Taskbar overlay
//! - System tray
//! - Startup/autostart
//! - Windows API / macOS API / Linux API

#[cfg(windows)]
pub mod windows;

#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "macos")]
pub mod macos;
