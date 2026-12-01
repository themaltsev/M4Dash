//! macOS startup/autostart.
//!
//! Uses LaunchAgent plist in ~/Library/LaunchAgents/.

use std::path::PathBuf;

/// Enable autostart.
pub fn enable_autostart() -> Result<(), String> {
    let home = dirs::home_dir().ok_or("No home dir")?;
    let agents = home.join("Library/LaunchAgents");
    let plist = agents.join("com.m4dash.agent.plist");

    std::fs::create_dir_all(&agents).map_err(|e| format!("Failed to create LaunchAgents dir: {}", e))?;

    let content = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.m4dash.agent</string>
    <key>ProgramArguments</key>
    <array>
        <string>/usr/local/bin/M4Dash</string>
        <string>--web</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>/tmp/m4dash.log</string>
    <key>StandardErrorPath</key>
    <string>/tmp/m4dash-error.log</string>
</dict>
</plist>
"#;

    std::fs::write(&plist, content).map_err(|e| format!("Failed to write plist: {}", e))?;
    Ok(())
}

/// Disable autostart.
pub fn disable_autostart() -> Result<(), String> {
    let home = dirs::home_dir().ok_or("No home dir")?;
    let plist = home.join("Library/LaunchAgents/com.m4dash.agent.plist");

    if plist.exists() {
        std::fs::remove_file(&plist).map_err(|e| format!("Failed to remove plist: {}", e))?;
    }
    Ok(())
}

/// Check if autostart is enabled.
pub fn is_autostart_enabled() -> bool {
    let home = dirs::home_dir().unwrap_or_default();
    let plist = home.join("Library/LaunchAgents/com.m4dash.agent.plist");
    plist.exists()
}
