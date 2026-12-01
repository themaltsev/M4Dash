//! M4Dash Core — platform-independent shared logic.
//!
//! This module contains the common data structures, settings management,
//! LLM monitoring, and HTTP API that work across Windows/Linux/macOS.
//! Platform-specific code (taskbar, tray, startup) lives in `src/platform/`.

pub mod sensors;
pub mod settings;
pub mod llm;
pub mod api;
pub mod history;
