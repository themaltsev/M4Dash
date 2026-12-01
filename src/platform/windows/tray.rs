//! Windows system tray integration.
//!
//! Uses tray-icon crate for the tray icon with context menu.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crate::core::sensors::Snapshot;
use crate::core::llm::LlmSnapshot;

/// System tray icon.
pub struct TrayIcon {
    icon: tray_icon::Icon,
    menu: tray_icon::Menu,
    shutdown: Arc<AtomicBool>,
}

impl TrayIcon {
    pub fn new(shutdown: Arc<AtomicBool>) -> Result<Self, String> {
        let icon = tray_icon::Icon::from_resource(1, None)
            .or_else(|_| tray_icon::Icon::from_path("assets/icons/M4Dash.ico"))
            .map_err(|e| format!("Failed to load tray icon: {}", e))?;

        let menu = tray_icon::Menu::new();

        Ok(Self {
            icon,
            menu,
            shutdown,
        })
    }

    /// Show the tray icon.
    pub fn show(&self) -> Result<(), String> {
        tray_icon::TrayIcon::builder()
            .with_menu(Box::new(self.menu.clone()))
            .with_icon(self.icon.clone())
            .with_tooltip("M4Dash".to_string())
            .build()
            .map_err(|e| format!("Failed to build tray icon: {}", e))?;
        Ok(())
    }

    /// Hide the tray icon.
    pub fn hide(&self) {
        // tray-icon doesn't expose hide directly
    }

    /// Update tray icon based on metrics.
    pub fn update(&self, snapshot: &Snapshot, llm: &LlmSnapshot) {
        // TODO: Update tooltip with live metrics
        // "CPU: 45% | GPU: 78% | RAM: 12/16 GB | LLM: 120 t/s"
    }
}

/// Open the web dashboard in the default browser.
pub fn open_web_dashboard() {
    use std::os::windows::ffi::OsStrExt;
    use windows::{
        core::PCWSTR,
        Win32::UI::Shell::ShellExecuteW,
        Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL,
    };
    let url = "http://127.0.0.1:17856";
    let url_wide: Vec<u16> = url.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let _ = ShellExecuteW(
            None,
            PCWSTR(b"open\0".as_ptr() as *const u16),
            PCWSTR(url_wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// Start the tray icon thread.
pub fn start(
    snapshot: Arc<tokio::sync::RwLock<Snapshot>>,
    llm: Arc<tokio::sync::RwLock<LlmSnapshot>>,
    shutdown: Arc<AtomicBool>,
) {
    let mut tray = match TrayIcon::new(shutdown.clone()) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Failed to create tray icon: {}", e);
            return;
        }
    };

    if let Err(e) = tray.show() {
        eprintln!("Failed to show tray icon: {}", e);
        return;
    }

    let interval = std::time::Duration::from_millis(1000);
    let mut last = std::time::Instant::now();

    std::thread::Builder::new()
        .name("m4-tray-icon".into())
        .spawn(move || {
            loop {
                if shutdown.load(std::sync::atomic::Ordering::SeqCst) {
                    break;
                }

                let now = std::time::Instant::now();
                if now.duration_since(last) >= interval {
                    last = now;

                    if let Ok(s) = snapshot.try_read() {
                        if let Ok(l) = llm.try_read() {
                            tray.update(&s, &l);
                        }
                    }
                }

                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        })
        .ok();
}
