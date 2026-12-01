//! Linux system tray integration.
//!
//! Uses libappindicator or tray-icon crate.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crate::core::sensors::Snapshot;
use crate::core::llm::LlmSnapshot;

/// System tray icon (Linux).
pub struct TrayIcon {
    shutdown: Arc<AtomicBool>,
}

impl TrayIcon {
    pub fn new(shutdown: Arc<AtomicBool>) -> Self {
        Self { shutdown }
    }

    /// Show the tray icon.
    pub fn show(&self) -> Result<(), String> {
        // TODO: Use libappindicator or tray-icon
        // tray-icon supports Linux via libayatana-appindicator
        Ok(())
    }

    /// Update tray icon based on metrics.
    pub fn update(&self, snapshot: &Snapshot, llm: &LlmSnapshot) {
        // TODO: Update tooltip
    }
}

/// Start the tray icon thread.
pub fn start(
    snapshot: Arc<tokio::sync::RwLock<Snapshot>>,
    llm: Arc<tokio::sync::RwLock<LlmSnapshot>>,
    shutdown: Arc<AtomicBool>,
) {
    let tray = TrayIcon::new(shutdown.clone());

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
