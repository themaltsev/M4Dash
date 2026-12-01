//! Linux startup/autostart.
//!
//! Uses XDG autostart directory (~/.config/autostart/).

use std::path::PathBuf;

/// Enable autostart.
pub fn enable_autostart() -> Result<(), String> {
    let dir = dirs::config_dir().ok_or("No config dir")?;
    let autostart = dir.join("autostart");
    let desktop_file = autostart.join("m4dash.desktop");

    std::fs::create_dir_all(&autostart).map_err(|e| format!("Failed to create autostart dir: {}", e))?;

    let content = r#"[Desktop Entry]
Type=Application
Name=M4Dash
Comment=PC Monitor
Exec=/usr/local/bin/M4Dash --web
Icon=m4dash
Terminal=false
X-GNOME-Autostart-enabled=true
"#;

    std::fs::write(&desktop_file, content).map_err(|e| format!("Failed to write desktop file: {}", e))?;
    Ok(())
}

/// Disable autostart.
pub fn disable_autostart() -> Result<(), String> {
    let dir = dirs::config_dir().ok_or("No config dir")?;
    let desktop_file = dir.join("autostart/m4dash.desktop");

    if desktop_file.exists() {
        std::fs::remove_file(&desktop_file).map_err(|e| format!("Failed to remove desktop file: {}", e))?;
    }
    Ok(())
}

/// Check if autostart is enabled.
pub fn is_autostart_enabled() -> bool {
    let dir = dirs::config_dir().unwrap_or_default();
    let desktop_file = dir.join("autostart/m4dash.desktop");
    desktop_file.exists()
}
