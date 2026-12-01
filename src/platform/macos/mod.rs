//! macOS platform adapter (stub — to be implemented).
//!
//! Will provide:
//! - Hardware sensor collection (IOKit, NVML, sysctl)
//! - Menu bar (NSStatusItem)
//! - LaunchAgent autostart
//! - System integration (NSWorkspace)

pub mod sensors;
pub mod menubar;
pub mod startup;
