//! Platform-independent settings management.
//!
//! Re-exports and extends the original config module with:
//! - Schema migration (v2 → v3 → v4)
//! - BackdropType enum
//! - Settings validation

pub use crate::config::{BackdropType, Language, LlmProvider, Settings, SpeedUnit, ThemeMode};

/// Map string to Language enum.
pub fn parse_language(s: &str) -> Language {
    match s.to_lowercase().as_str() {
        "ru" => Language::Russian,
        "en" => Language::English,
        "pt" => Language::PortugueseBrazil,
        "fa" => Language::Persian,
        "es" => Language::Spanish,
        "fr" => Language::French,
        "it" => Language::Italian,
        _ => Language::English,
    }
}

/// Validate settings after loading. Returns errors if invalid.
pub fn validate(s: &Settings) -> Result<(), String> {
    if s.accent_color == [0, 0, 0] {
        return Err("accent_color cannot be [0,0,0]".into());
    }
    if s.surface_opacity < 0.0 || s.surface_opacity > 1.0 {
        return Err("surface_opacity must be 0.0–1.0".into());
    }
    if s.glass_intensity < 0.0 || s.glass_intensity > 1.0 {
        return Err("glass_intensity must be 0.0–1.0".into());
    }
    if s.refresh_ms < 100 {
        return Err("refresh_ms must be >= 100".into());
    }
    Ok(())
}
