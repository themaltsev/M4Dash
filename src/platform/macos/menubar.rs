//! macOS menu bar integration.
//!
//! Uses NSStatusItem for the menu bar icon.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crate::core::sensors::Snapshot;
use crate::core::llm::LlmSnapshot;

/// Menu bar icon (macOS).
pub struct MenuBarIcon {
    shutdown: Arc<AtomicBool>,
}

impl MenuBarIcon {
    pub fn new(shutdown: Arc<AtomicBool>) -> Self {
        Self { shutdown }
    }

    /// Show the menu bar icon.
    pub fn show(&self) -> Result<(), String> {
        // TODO: Use objc to create NSStatusItem
        // Uses NSStatusBar + NSStatusItem + NSMenu
        Ok(())
    }

    /// Update menu bar icon based on metrics.
    pub fn update(&self, snapshot: &Snapshot, llm: &LlmSnapshot) {
        // TODO: Update tooltip
    }
}

/// Start the menu bar icon thread.
pub fn start(
    snapshot: Arc<tokio::sync::RwLock<Snapshot>>,
    llm: Arc<tokio::sync::RwLock<LlmSnapshot>>,
    shutdown: Arc<AtomicBool>,
) {
    let icon = MenuBarIcon::new(shutdown.clone());

    if let Err(e) = icon.show() {
        eprintln!("Failed to show menu bar icon: {}", e);
        return;
    }

    let interval = std::time::Duration::from_millis(1000);
    let mut last = std::time::Instant::now();

    std::thread::Builder::new()
        .name("m4-menubar-icon".into())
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
                            icon.update(&s, &l);
                        }
                    }
                }

                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        })
        .ok();
}
