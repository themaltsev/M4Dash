//! Linux platform adapter (stub — to be implemented).
//!
//! Will provide:
//! - Hardware sensor collection (lm-sensors, NVML, /sys)
//! - System tray
//! - Startup/autostart (XDG autostart)
//! - Desktop integration (DBus)

pub mod sensors;
pub mod tray;
pub mod startup;
