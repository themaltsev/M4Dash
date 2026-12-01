//! Windows taskbar overlay.
//!
//! Creates a child window of Shell_TrayWnd that displays live metrics.
//! Uses DWM for glass effect.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use crate::core::sensors::Snapshot;
use crate::core::llm::LlmSnapshot;

/// Taskbar overlay window handle.
pub struct TaskbarOverlay {
    hwnd: Option<isize>,
    shutdown: Arc<AtomicBool>,
}

impl TaskbarOverlay {
    pub fn new(shutdown: Arc<AtomicBool>) -> Self {
        Self {
            hwnd: None,
            shutdown,
        }
    }

    /// Create the taskbar overlay window.
    pub fn create(&mut self) -> Result<(), String> {
        // TODO: Create child window of Shell_TrayWnd
        // Uses CreateWindowEx with WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS
        // Parent: Shell_TrayWnd (find via FindWindowW)
        // Position: bottom of screen, full width
        // Style: DWMWA_SYSTEMBACKDROP_TYPE for glass
        Ok(())
    }

    /// Update the taskbar overlay with new data.
    pub fn update(&self, snapshot: &Snapshot, llm: &LlmSnapshot) {
        // TODO: Update window text/graphics
        // Draw metrics using GDI or Direct2D
        // CPU%, GPU%, RAM%, LLM t/s
    }

    /// Destroy the taskbar overlay window.
    pub fn destroy(&mut self) {
        if let Some(hwnd) = self.hwnd {
            unsafe {
                use windows::Win32::UI::WindowsAndMessaging::{DestroyWindow, SendMessageW};
                SendMessageW(hwnd, 0x0011, 0, 0); // WM_CLOSE
                DestroyWindow(hwnd);
            }
        }
        self.hwnd = None;
    }
}

/// Start the taskbar overlay thread.
pub fn start(
    snapshot: Arc<tokio::sync::RwLock<Snapshot>>,
    llm: Arc<tokio::sync::RwLock<LlmSnapshot>>,
    shutdown: Arc<AtomicBool>,
) {
    let mut overlay = TaskbarOverlay::new(shutdown.clone());

    if overlay.create().is_ok() {
        let interval = Duration::from_millis(500);
        let mut last = std::time::Instant::now();

        std::thread::Builder::new()
            .name("m4-taskbar-overlay".into())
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
                                overlay.update(&s, &l);
                            }
                        }
                    }

                    std::thread::sleep(Duration::from_millis(100));
                }

                overlay.destroy();
            })
            .ok();
    }
}
