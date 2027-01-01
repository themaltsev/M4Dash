//! Native child window hosted directly inside the Windows taskbar.
//!
//! TrafficMonitor uses a separate native window parented to Shell_TrayWnd.  Do
//! the same here instead of asking egui/winit to create a second top-level
//! viewport and trying to locate/reparent that window after the fact.
use std::os::windows::ffi::OsStrExt;
use std::sync::{
    atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, AtomicU8, Ordering},
    LazyLock, Mutex, Once,
};
use std::{
    collections::HashSet,
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
};
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::Gdi::{
            AddFontResourceExW, BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW,
            EndPaint, FillRect, GetDC, InvalidateRect, ReleaseDC, SelectObject, SetBkMode,
            SetTextColor, UpdateWindow, BACKGROUND_MODE, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET,
            DEFAULT_QUALITY, DT_CALCRECT, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER,
            FR_PRIVATE, FW_BOLD, OUT_DEFAULT_PRECIS, TRANSPARENT, VARIABLE_PITCH,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
            DispatchMessageW, FindWindowExW, FindWindowW, GetClientRect, GetCursorPos, GetParent,
            GetWindowLongPtrW, GetWindowRect, PeekMessageW, RegisterClassW,
            SetLayeredWindowAttributes, SetParent, SetWindowLongPtrW, SetWindowPos, ShowWindow,
            TrackPopupMenu, TranslateMessage, GWL_STYLE, LWA_COLORKEY, MF_STRING, PM_REMOVE,
            SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_SHOWNA, TPM_NONOTIFY,
            TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_CONTEXTMENU, WM_ERASEBKGND, WM_PAINT, WNDCLASSW,
            WS_CHILD, WS_CLIPSIBLINGS, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
        },
    },
};

const CLASS_NAME: &str = "M4Dash.NativeTaskbarMetrics";
const OVERLAY_INSET_PX: i32 = 8;
const GROUP_DIVIDER_RGB: COLORREF = COLORREF(0x00707070);
static REGISTER_CLASS: Once = Once::new();
static CHILD: AtomicIsize = AtomicIsize::new(0);
static FONT_SIZE_BITS: AtomicU32 = AtomicU32::new(14.0f32.to_bits());
static COLUMN_SPACING_PX: AtomicU32 = AtomicU32::new(16);
static RIGHT_MARGIN_PX: AtomicU32 = AtomicU32::new(100);
static TEXT_RGB: AtomicU32 = AtomicU32::new(0x00_EB_EB_EBu32);
static DRAW_STYLE_KEY: AtomicU64 = AtomicU64::new(0);
static DRAW_DATA_KEY: AtomicU64 = AtomicU64::new(0);
static FONT_NAME: Mutex<String> = Mutex::new(String::new());
static DRAW_COLUMNS: Mutex<Vec<(String, String, u16)>> = Mutex::new(Vec::new());
static PRIVATE_FONTS: LazyLock<Mutex<HashSet<PathBuf>>> =
    LazyLock::new(|| Mutex::new(HashSet::new()));
static FIRST_CALL_LOGGED: AtomicBool = AtomicBool::new(false);
static EMPTY_LOGGED: AtomicBool = AtomicBool::new(false);
static WINDOW_LOGGED: AtomicBool = AtomicBool::new(false);
static CREATE_ERROR_LOGGED: AtomicBool = AtomicBool::new(false);
static POSITION_LOGGED: AtomicBool = AtomicBool::new(false);
static TASKBAR_ACTION: AtomicU8 = AtomicU8::new(0);

pub fn take_taskbar_action() -> u8 {
    TASKBAR_ACTION.swap(0, Ordering::AcqRel)
}

pub fn show_text_overlay(
    columns: Vec<(String, u16)>,
    font_size: f32,
    color: [u8; 3],
    font_family: &str,
    column_spacing_px: u16,
    right_margin_px: u16,
    font_path: Option<&Path>,
) {
    if columns.is_empty() {
        if !EMPTY_LOGGED.swap(true, Ordering::Relaxed) {
            diagnostic("taskbar renderer called with zero visible columns");
        }
        hide_text_overlay();
        return;
    }
    if !FIRST_CALL_LOGGED.swap(true, Ordering::Relaxed) {
        diagnostic(&format!(
            "taskbar renderer called with {} columns",
            columns.len()
        ));
    }

    let (style_changed, data_changed) = store_draw_model(
        &columns,
        font_size,
        color,
        font_family,
        column_spacing_px,
        right_margin_px,
        font_path,
    );

    unsafe {
        let taskbar = match taskbar_hwnd() {
            Ok(hwnd) => hwnd,
            Err(e) => {
                diagnostic(&format!("FindWindow Shell_TrayWnd failed: {e}"));
                return;
            }
        };
        let child = match ensure_child(taskbar) {
            Ok(hwnd) => hwnd,
            Err(e) => {
                if !CREATE_ERROR_LOGGED.swap(true, Ordering::Relaxed) {
                    diagnostic(&format!("Create taskbar child failed: {e}"));
                }
                return;
            }
        };
        if !position_child(taskbar, child) {
            let _ = ShowWindow(child, windows::Win32::UI::WindowsAndMessaging::SW_HIDE);
            return;
        }
        // Metrics, font, and spacing update the stored draw model directly;
        // invalidate the GDI child whenever any of those values change.
        if style_changed || data_changed {
            let _ = InvalidateRect(Some(child), None, true);
            let _ = UpdateWindow(child);
        }
        let _ = ShowWindow(child, SW_SHOWNA);
        if !WINDOW_LOGGED.swap(true, Ordering::Relaxed) {
            diagnostic(&format!(
                "taskbar child visible: hwnd={:?}, parent={:?}",
                child, taskbar
            ));
        }
    }
}

/// Keep the Windows taskbar overlay live while the WebView window is hidden.
pub fn start_webview_refresher(
    settings: std::sync::Arc<std::sync::RwLock<crate::config::Settings>>,
    hardware: std::sync::Arc<std::sync::RwLock<crate::hardware::Snapshot>>,
    extra: std::sync::Arc<std::sync::RwLock<crate::hardware::ExtraSnapshot>>,
    llm: std::sync::Arc<std::sync::RwLock<crate::llm::LlmSnapshot>>,
    shutdown: std::sync::Arc<AtomicBool>,
) {
    std::thread::Builder::new()
        .name("m4-webview-taskbar".into())
        .spawn(move || {
            use std::sync::atomic::Ordering;
            while !shutdown.load(Ordering::Acquire) {
                let current = settings
                    .read()
                    .map(|value| value.clone())
                    .unwrap_or_default();
                if !current.show_taskbar {
                    hide_text_overlay();
                } else {
                    let snapshot = hardware.read().map(|v| v.clone()).unwrap_or_default();
                    let extra = extra.read().map(|v| v.clone()).unwrap_or_default();
                    let llm = llm.read().map(|v| v.clone()).unwrap_or_default();
                    let mut visible = Vec::new();
                    for (index, group) in current.layout_groups.iter().enumerate() {
                        let top = taskbar_metric(&group.first, &current, &snapshot, &extra, &llm)
                            .unwrap_or_default();
                        let bottom =
                            taskbar_metric(&group.second, &current, &snapshot, &extra, &llm)
                                .unwrap_or_default();
                        if !top.is_empty() || !bottom.is_empty() {
                            visible.push((format!("{top}\n{bottom}"), group.width_chars));
                        }
                        let _ = index;
                    }
                    let font_path =
                        current
                            .custom_fonts
                            .get(&current.font_family)
                            .and_then(|file| {
                                crate::config::Settings::data_dir()
                                    .ok()
                                    .map(|dir| dir.join("fonts").join(file))
                            });
                    show_text_overlay(
                        visible,
                        current.font_size,
                        current.text_color,
                        &current.font_family,
                        current.column_spacing_px,
                        current.taskbar_right_margin_px,
                        font_path.as_deref(),
                    );
                }
                let delay = settings
                    .read()
                    .map(|s| s.refresh_ms.clamp(250, 10_000))
                    .unwrap_or(1000);
                let until = std::time::Instant::now() + std::time::Duration::from_millis(delay);
                while std::time::Instant::now() < until && !shutdown.load(Ordering::Acquire) {
                    pump_taskbar_messages();
                    std::thread::sleep(std::time::Duration::from_millis(16));
                }
            }
            hide_text_overlay();
        })
        .ok();
}

fn pump_taskbar_messages() {
    use windows::Win32::UI::WindowsAndMessaging::MSG;
    let mut message = MSG::default();
    unsafe {
        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&message);
            let _ = DispatchMessageW(&message);
        }
    }
}

fn taskbar_metric(
    id: &str,
    settings: &crate::config::Settings,
    snapshot: &crate::hardware::Snapshot,
    extra: &crate::hardware::ExtraSnapshot,
    llm: &crate::llm::LlmSnapshot,
) -> Option<String> {
    let name = |key: &str, fallback: &str| -> String {
        settings
            .custom_names
            .get(key)
            .filter(|v| !v.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| fallback.to_owned())
    };
    let value = match id {
        "cpu" if settings.show_cpu => {
            let mut parts = vec![format!("{}:", name("cpu", "CPU"))];
            let frequency_mhz = extra
                .cpu_frequency_mhz
                .filter(|value| value.is_finite() && *value > 0.0)
                .or_else(|| {
                    (snapshot.cpu_frequency_mhz > 0).then_some(snapshot.cpu_frequency_mhz as f32)
                });
            if let Some(mhz) = frequency_mhz {
                parts.push(format!("{:.1} GHz", mhz as f64 / 1000.0));
            }
            parts.push(format!("{:.0}%", snapshot.cpu_usage));
            if let Some(temperature) = extra
                .cpu_temperature_c
                .or(snapshot.cpu_temperature_c)
                .filter(|value| value.is_finite())
            {
                parts.push(format!("{temperature:.0}°C"));
            }
            parts.join(" ")
        }
        "gpu" if settings.show_gpu => {
            let mut parts = vec![format!(
                "{} {}%",
                name("gpu", "GPU"),
                snapshot
                    .gpu_utilization_pct
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "—".into())
            )];
            if let Some(temperature) = snapshot.gpu_temp_c {
                parts.push(format!("{temperature}°C"));
            }
            match (snapshot.vram_used_mib, snapshot.vram_total_mib) {
                (Some(used), Some(total)) if total > 0 => {
                    let usage = (used as f64 / total as f64 * 100.0).clamp(0.0, 100.0);
                    parts.push(format!(
                        "{:.1}/{:.1} GB {usage:.0}%",
                        used as f64 / 1024.0,
                        total as f64 / 1024.0
                    ));
                }
                (used, total) if used.is_some() || total.is_some() => parts.push(format!(
                    "{}/{} GB",
                    used.map(|value| format!("{:.1}", value as f64 / 1024.0))
                        .unwrap_or_else(|| "—".into()),
                    total
                        .map(|value| format!("{:.1}", value as f64 / 1024.0))
                        .unwrap_or_else(|| "—".into())
                )),
                _ => {}
            }
            parts.join(" ")
        }
        "ram" if settings.show_ram => {
            const GIB: f64 = 1_073_741_824.0;
            let ram_type = extra
                .memory_type
                .as_deref()
                .filter(|value| !value.trim().is_empty())
                .unwrap_or("RAM");
            let ram_name = name("ram", ram_type);
            let mut parts = vec![ram_name];
            if let Some(mhz) = extra.memory_speed_mhz {
                parts.push(if mhz >= 1000 {
                    format!("{:.1} GHz", mhz as f64 / 1000.0)
                } else {
                    format!("{mhz} MHz")
                });
            }
            if snapshot.ram_total_bytes > 0 {
                parts.push(format!(
                    "{:.1}/{:.1} GB",
                    snapshot.ram_used_bytes as f64 / GIB,
                    snapshot.ram_total_bytes as f64 / GIB
                ));
                parts.push(format!(
                    "{:.0}%",
                    snapshot.ram_used_bytes as f64 * 100.0 / snapshot.ram_total_bytes as f64
                ));
            } else {
                parts.push("—".into());
            }
            parts.join(" ")
        }
        "llm" if settings.show_llm => {
            let phase = taskbar_llm_phase_label(llm.phase);
            let rate = crate::llm::taskbar_speed(llm);
            let label = if matches!(
                llm.phase,
                crate::llm::LlmPhase::NoModel | crate::llm::LlmPhase::Offline
            ) {
                name("llm", "LLM")
            } else {
                llm.model
                    .as_deref()
                    .filter(|model| !model.trim().is_empty())
                    .map(compact_model_name)
                    .unwrap_or_else(|| name("llm", "LLM"))
            };
            format!(
                "{label} · {phase}{}",
                rate.map(|(v, approximate)| format!(
                    " · {}{v:.1} t/s",
                    if approximate { "~" } else { "" }
                ))
                .unwrap_or_default()
            )
        }
        "motherboard" if settings.show_motherboard => {
            extra.motherboard_name.clone().unwrap_or_default()
        }
        "network:rx" | "network:tx" if settings.show_network => {
            let rx = id.ends_with("rx");
            let total = snapshot
                .networks
                .iter()
                .filter(|n| {
                    settings
                        .network_visibility
                        .get(&n.name)
                        .copied()
                        .unwrap_or(true)
                })
                .fold(0u64, |sum, n| {
                    sum.saturating_add(if rx {
                        n.received_bytes_per_sec
                    } else {
                        n.sent_bytes_per_sec
                    })
                });
            format!(
                "{} {:.2} {}",
                if rx { "↓" } else { "↑" },
                settings.network_speed_unit.value(total),
                settings.network_speed_unit.label()
            )
        }
        _ if id.starts_with("network:") && settings.show_network => {
            let rest = &id[8..];
            let (network, direction) = rest.rsplit_once(':')?;
            let n = snapshot.networks.iter().find(|n| n.name == network)?;
            if !settings
                .network_visibility
                .get(network)
                .copied()
                .unwrap_or(true)
            {
                return None;
            }
            let (arrow, bps) = match direction {
                "rx" => ("↓", n.received_bytes_per_sec),
                "tx" => ("↑", n.sent_bytes_per_sec),
                _ => return None,
            };
            format!(
                "{} {arrow} {:.2} {}",
                n.name,
                settings.network_speed_unit.value(bps),
                settings.network_speed_unit.label()
            )
        }
        _ if id.starts_with("disk:") && settings.show_disks => {
            let disk_id = id.strip_prefix("disk:")?.strip_suffix(":rw")?;
            let disk = snapshot.disks.iter().find(|d| d.id == disk_id)?;
            if !settings
                .disk_visibility
                .get(disk_id)
                .copied()
                .unwrap_or(true)
            {
                return None;
            }
            let unit = settings
                .disk_speed_units
                .get(disk_id)
                .copied()
                .unwrap_or_default();
            let percent_mode = settings.disk_percent_modes
                .get(disk_id)
                .copied()
                .unwrap_or_default();
            let fill = disk.usage_pct()
                .map(|pct| format!("{:.0}%", percent_mode.value(pct).round()))
                .unwrap_or_else(|| "—%".into());
            format!(
                "{} {} R:{:.2} / W:{:.2} {}",
                name(disk_id, &disk.name),
                fill,
                unit.value(disk.read_bytes_per_sec),
                unit.value(disk.written_bytes_per_sec),
                unit.label()
            )
        }
        _ if id.starts_with("board-sensor:") && settings.show_motherboard => {
            let sensor = extra
                .motherboard_sensors
                .iter()
                .find(|sensor| format!("board-sensor:{}:{}", sensor.kind, sensor.name) == id)?;
            if !settings
                .motherboard_sensor_visibility
                .get(id)
                .copied()
                .unwrap_or(false)
            {
                return None;
            }
            format!(
                "{} {:.0}{}",
                name(id, &sensor.name),
                sensor.value,
                match sensor.kind.as_str() {
                    "Temperature" => "°C",
                    "Fan" => " RPM",
                    "Voltage" => " V",
                    "Clock" => " MHz",
                    "Load" | "Control" | "Level" | "Humidity" => "%",
                    "Power" => " W",
                    _ => "",
                }
            )
        }
        _ => return None,
    };
    Some(value)
}

// Keep concise Russian LLM states in the taskbar regardless of GUI language.
fn taskbar_llm_phase_label(phase: crate::llm::LlmPhase) -> &'static str {
    use crate::llm::LlmPhase;
    match phase {
        LlmPhase::Pp | LlmPhase::Preparing => "Подготовка",
        LlmPhase::Tg => "Генерация",
        LlmPhase::Loading => "Загрузка",
        LlmPhase::Unloading => "Выгрузка",
        LlmPhase::Idle => "Ожидание",
        LlmPhase::Offline => "Нет связи",
        LlmPhase::Unknown => "Неизвестно",
        LlmPhase::NoModel => "Нет модели",
    }
}

fn compact_model_name(model: &str) -> String {
    // Taskbar shows the model family/version, not quantization or checkpoint suffixes.
    // Examples: Qwen4-35B-A3B-UD-Q4_K_M -> Qwen4, Qwen3.8-4B -> Qwen3.8.
    let trimmed = model.trim();
    let first = trimmed.split(['-', '_', ' ', '/']).next().unwrap_or("");
    if !first.is_empty() {
        return first.to_owned();
    }
    "LLM".to_owned()
}

/// Update the native taskbar child from a background worker. The egui viewport
/// can be hidden in tray mode and stop producing frames, so telemetry refresh
/// must not depend on `eframe::App::update` continuing to run.
pub fn refresh_text_overlay(
    columns: Vec<(String, u16)>,
    font_size: f32,
    color: [u8; 3],
    font_family: &str,
    column_spacing_px: u16,
    right_margin_px: u16,
    font_path: Option<&Path>,
) {
    if columns.is_empty() {
        hide_text_overlay();
        return;
    }
    let (style_changed, data_changed) = store_draw_model(
        &columns,
        font_size,
        color,
        font_family,
        column_spacing_px,
        right_margin_px,
        font_path,
    );
    let raw = CHILD.load(Ordering::Relaxed);
    if raw == 0 {
        return;
    }
    unsafe {
        let child = HWND(raw as *mut _);
        if !windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(child)).as_bool() {
            return;
        }
        let positioned = taskbar_hwnd()
            .map(|taskbar| position_child(taskbar, child))
            .unwrap_or(false);
        if !positioned {
            let _ = ShowWindow(child, windows::Win32::UI::WindowsAndMessaging::SW_HIDE);
            return;
        }
        if style_changed || data_changed {
            let _ = InvalidateRect(Some(child), None, true);
            let _ = UpdateWindow(child);
        }
        let _ = ShowWindow(child, SW_SHOWNA);
    }
}

fn store_draw_model(
    columns: &[(String, u16)],
    font_size: f32,
    color: [u8; 3],
    font_family: &str,
    column_spacing_px: u16,
    right_margin_px: u16,
    font_path: Option<&Path>,
) -> (bool, bool) {
    FONT_SIZE_BITS.store(font_size.max(6.0).to_bits(), Ordering::Relaxed);
    COLUMN_SPACING_PX.store(u32::from(column_spacing_px), Ordering::Relaxed);
    RIGHT_MARGIN_PX.store(u32::from(right_margin_px.min(400)), Ordering::Relaxed);
    if let Some(path) = font_path {
        register_private_font(path);
    }
    let rgb = u32::from(color[0]) | (u32::from(color[1]) << 8) | (u32::from(color[2]) << 16);
    TEXT_RGB.store(rgb, Ordering::Relaxed);
    if let Ok(mut font) = FONT_NAME.lock() {
        *font = font_family.to_string();
    }
    let family_hash = font_family
        .bytes()
        .fold(0xcbf29ce484222325u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        });
    let path_hash = font_path
        .map(|path| {
            path.as_os_str()
                .encode_wide()
                .fold(0xcbf29ce484222325u64, |hash, unit| {
                    (hash ^ u64::from(unit)).wrapping_mul(0x100000001b3)
                })
        })
        .unwrap_or_default();
    let style_key = family_hash
        ^ path_hash.rotate_left(29)
        ^ u64::from(font_size.max(6.0).to_bits()).rotate_left(17)
        ^ u64::from(right_margin_px.min(400)).rotate_left(9)
        ^ u64::from(rgb).rotate_left(41);
    let style_changed = DRAW_STYLE_KEY.swap(style_key, Ordering::Relaxed) != style_key;
    let draw_columns: Vec<(String, String, u16)> = columns
        .iter()
        .map(|(column, width)| {
            (
                column.lines().next().unwrap_or_default().to_owned(),
                column.lines().nth(1).unwrap_or_default().to_owned(),
                *width,
            )
        })
        .collect();
    if let Ok(mut current) = DRAW_COLUMNS.lock() {
        *current = draw_columns.clone();
    }
    let data_key = draw_columns
        .iter()
        .flat_map(|(top, bottom, width)| {
            top.chars()
                .chain(['\n'])
                .chain(bottom.chars())
                .chain(['\0', char::from_u32(u32::from(*width)).unwrap_or('\0')])
        })
        .fold(
            0xcbf29ce484222325u64 ^ u64::from(column_spacing_px),
            |hash, character| (hash ^ u64::from(character as u32)).wrapping_mul(0x100000001b3),
        );
    let data_changed = DRAW_DATA_KEY.swap(data_key, Ordering::Relaxed) != data_key;
    (style_changed, data_changed)
}

fn register_private_font(path: &Path) {
    let Ok(path) = std::fs::canonicalize(path) else {
        return;
    };
    let Ok(mut loaded) = PRIVATE_FONTS.lock() else {
        return;
    };
    if loaded.contains(&path) {
        return;
    }
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let count = unsafe { AddFontResourceExW(PCWSTR(wide.as_ptr()), FR_PRIVATE, None) };
    if count > 0 {
        loaded.insert(path);
    } else {
        diagnostic("AddFontResourceExW failed for selected portable font");
    }
}

pub fn hide_text_overlay() {
    let raw = CHILD.load(Ordering::Relaxed);
    if raw != 0 {
        unsafe {
            let hwnd = HWND(raw as *mut _);
            let _ = ShowWindow(hwnd, windows::Win32::UI::WindowsAndMessaging::SW_HIDE);
        }
    }
}

unsafe fn taskbar_hwnd() -> windows::core::Result<HWND> {
    let class: Vec<u16> = "Shell_TrayWnd\0".encode_utf16().collect();
    FindWindowW(PCWSTR(class.as_ptr()), PCWSTR::null())
}

unsafe fn ensure_child(taskbar: HWND) -> windows::core::Result<HWND> {
    let existing = CHILD.load(Ordering::Relaxed);
    if existing != 0 {
        let hwnd = HWND(existing as *mut _);
        if windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(hwnd)).as_bool() {
            return Ok(hwnd);
        }
        CHILD.store(0, Ordering::Relaxed);
    }

    REGISTER_CLASS.call_once(|| {
        let class_name: Vec<u16> = format!("{CLASS_NAME}\0").encode_utf16().collect();
        let instance = unsafe { GetModuleHandleW(PCWSTR::null()) }
            .map(|m| m.into())
            .unwrap_or_default();
        let class = WNDCLASSW {
            lpfnWndProc: Some(taskbar_wnd_proc),
            hInstance: instance,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        let _ = unsafe { RegisterClassW(&class) };
    });

    let class_name: Vec<u16> = format!("{CLASS_NAME}\0").encode_utf16().collect();
    let title: Vec<u16> = "\0".encode_utf16().collect();
    let hwnd = CreateWindowExW(
        WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
        PCWSTR(class_name.as_ptr()),
        PCWSTR(title.as_ptr()),
        WS_POPUP,
        0,
        0,
        1,
        1,
        None,
        None,
        Some(GetModuleHandleW(PCWSTR::null())?.into()),
        None,
    )?;
    // Windows 11's taskbar composition bridge can cover an ordinary child
    // HWND. TrafficMonitor's GDI renderer uses a layered color-key window;
    // mirror that so Explorer composites the text over its taskbar surface.
    if let Err(e) = SetLayeredWindowAttributes(hwnd, COLORREF(1), 255, LWA_COLORKEY) {
        diagnostic(&format!("SetLayeredWindowAttributes failed: {e}"));
    }
    // TrafficMonitor creates its taskbar dialog first, then reparents it.
    // Creating a WS_CHILD+WS_EX_LAYERED window directly under Explorer can
    // fail on Windows 11, so follow the same top-level-then-parent sequence.
    let parent_result = SetParent(hwnd, Some(taskbar));
    if parent_result.is_err() && GetParent(hwnd).ok() != Some(taskbar) {
        return parent_result.map(|_| hwnd);
    }
    let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
    let style = (style & !(WS_POPUP.0 as isize)) | WS_CHILD.0 as isize | WS_CLIPSIBLINGS.0 as isize;
    SetWindowLongPtrW(hwnd, GWL_STYLE, style);
    CHILD.store(hwnd.0 as isize, Ordering::Relaxed);
    Ok(hwnd)
}

fn diagnostic(message: &str) {
    let Some(path) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("taskbar-diagnostic.log")))
    else {
        return;
    };
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let _ = writeln!(file, "{timestamp} {message}");
    }
}

unsafe fn position_child(taskbar: HWND, child: HWND) -> bool {
    let mut client = RECT::default();
    if GetClientRect(taskbar, &mut client).is_err() {
        return false;
    }
    let mut taskbar_screen = RECT::default();
    if GetWindowRect(taskbar, &mut taskbar_screen).is_err() {
        return false;
    }
    let width = client.right - client.left;
    if width < 2 {
        return false;
    }
    let height = (client.bottom - client.top).max(32);

    // Windows 11 exposes the Start and notification-area windows as children
    // of Shell_TrayWnd. Anchor the metrics between them, with safe fallbacks
    // for builds where Explorer does not expose either child.
    let start_class: Vec<u16> = "Start\0".encode_utf16().collect();
    let notify_class: Vec<u16> = "TrayNotifyWnd\0".encode_utf16().collect();
    let tasklist_class: Vec<u16> = "MSTaskListWClass\0".encode_utf16().collect();
    let rebar_class: Vec<u16> = "ReBarWindow32\0".encode_utf16().collect();
    let start = FindWindowExW(
        Some(taskbar),
        None,
        PCWSTR(start_class.as_ptr()),
        PCWSTR::null(),
    )
    .ok();
    let notify = FindWindowExW(
        Some(taskbar),
        None,
        PCWSTR(notify_class.as_ptr()),
        PCWSTR::null(),
    )
    .ok();
    let rebar = FindWindowExW(
        Some(taskbar),
        None,
        PCWSTR(rebar_class.as_ptr()),
        PCWSTR::null(),
    )
    .ok();
    let tasklist = rebar.and_then(|parent| {
        FindWindowExW(
            Some(parent),
            None,
            PCWSTR(tasklist_class.as_ptr()),
            PCWSTR::null(),
        )
        .ok()
    });
    let mut start_rect = RECT::default();
    let mut notify_rect = RECT::default();
    let mut tasklist_rect = RECT::default();
    let start_right = start
        .filter(|h| GetWindowRect(*h, &mut start_rect).is_ok())
        .map(|_| start_rect.right - taskbar_screen.left + 8)
        .unwrap_or(190);
    // The Start button is not the end of the taskbar controls on Windows 11:
    // search and pinned apps live in MSTaskListWClass. Reserve their full
    // rectangle so metrics begin in the free section instead of covering icons.
    let controls_right = tasklist
        .or(rebar)
        .filter(|h| GetWindowRect(*h, &mut tasklist_rect).is_ok())
        .map(|_| tasklist_rect.right - taskbar_screen.left + 8)
        .unwrap_or(start_right);
    let notify_left = notify
        .filter(|h| GetWindowRect(*h, &mut notify_rect).is_ok())
        .map(|_| notify_rect.left - taskbar_screen.left)
        .unwrap_or(width - 250);
    // On current Win11 builds the composition-hosted pinned buttons extend a
    // little past the legacy task-list HWND's reported rectangle. Keep a
    // 180-DPI-unit gutter after that HWND so labels do not cover pinned icons.
    let anchor_left = controls_right
        .saturating_add(180)
        .max(start_right)
        .clamp(0, width.saturating_sub(240));
    // The configured margin is outside the HWND. Never move its right edge
    // back toward the tray or substitute a large invisible click target.
    let Some((left, child_width)) = overlay_bounds(
        width,
        anchor_left,
        notify_left,
        RIGHT_MARGIN_PX.load(Ordering::Relaxed) as i32,
        measure_overlay_width(child),
    ) else {
        return false;
    };
    if !POSITION_LOGGED.swap(true, Ordering::Relaxed) {
        diagnostic(&format!(
            "taskbar metric bounds: controls_right={controls_right}, notify_left={notify_left}, left={left}, width={child_width}"
        ));
    }

    SetWindowPos(
        child,
        None,
        left,
        0,
        child_width,
        height,
        SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
    )
    .is_ok()
}

fn overlay_bounds(
    taskbar_width: i32,
    anchor_left: i32,
    notify_left: i32,
    margin: i32,
    content_width: i32,
) -> Option<(i32, i32)> {
    if taskbar_width <= 0 || content_width <= 0 {
        return None;
    }
    let right = notify_left.saturating_sub(margin.max(0)).clamp(0, taskbar_width);
    let available = right.saturating_sub(anchor_left.max(0));
    if available <= OVERLAY_INSET_PX + 1 {
        return None;
    }
    let width = content_width.saturating_add(OVERLAY_INSET_PX).min(available);
    Some((right - width, width))
}

// The last group owns half a gap plus the divider pixel. Its divider is
// the actual right edge of the HWND; the tray margin stays outside it.
fn group_divider_offset(spacing: i32) -> i32 {
    spacing.max(1) / 2
}

fn group_layout_width(widths: &[i32], spacing: i32) -> i32 {
    if widths.is_empty() {
        return 0;
    }
    let spacing = spacing.max(1);
    widths.iter().sum::<i32>()
        + spacing * widths.len().saturating_sub(1) as i32
        + group_divider_offset(spacing) + 1
}

fn point_in_rect(point: POINT, rect: RECT) -> bool {
    point.x >= rect.left && point.x < rect.right
        && point.y >= rect.top && point.y < rect.bottom
}

/// Measure the exact pixel width of all taskbar columns with the configured
/// font, mirroring the WM_PAINT layout so the window can hug its content.
fn measure_overlay_width(hwnd: HWND) -> i32 {
    let Ok(columns) = DRAW_COLUMNS.lock() else {
        return 0;
    };
    if columns.is_empty() {
        return 0;
    }
    let point_size = f32::from_bits(FONT_SIZE_BITS.load(Ordering::Relaxed));
    let height = -((point_size * 96.0 / 72.0).round() as i32).max(8);
    let face = FONT_NAME
        .lock()
        .map(|s| s.clone())
        .unwrap_or_else(|_| "Segoe UI".to_string());
    let face_wide: Vec<u16> = format!("{face}\0").encode_utf16().collect();
    let hdc = unsafe { GetDC(Some(hwnd)) };
    if hdc.is_invalid() {
        return 0;
    }
    let font = unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            DEFAULT_QUALITY,
            VARIABLE_PITCH.0 as u32,
            PCWSTR(face_wide.as_ptr()),
        )
    };
    let old_font = unsafe { SelectObject(hdc, font.into()) };
    let spacing = (COLUMN_SPACING_PX.load(Ordering::Relaxed) as i32).max(1);
    let widths: Vec<i32> = columns
        .iter()
        .map(|(_, _, width)| unsafe { measure_text(hdc, &"0".repeat(usize::from(*width))) })
        .collect();
    unsafe {
        let _ = SelectObject(hdc, old_font);
        let _ = DeleteObject(font.into());
        let _ = ReleaseDC(Some(hwnd), hdc);
    }
    group_layout_width(&widths, spacing)
}

unsafe extern "system" fn taskbar_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CONTEXTMENU => {
            // WM_CONTEXTMENU carries signed screen coordinates. Ignore messages
            // from other windows or outside the current overlay rectangle.
            if wparam.0 != hwnd.0 as usize {
                return DefWindowProcW(hwnd, msg, wparam, lparam);
            }
            let mut point = POINT {
                x: (lparam.0 as u16 as i16) as i32,
                y: ((lparam.0 >> 16) as u16 as i16) as i32,
            };
            if point.x == -1 && point.y == -1 && GetCursorPos(&mut point).is_err() {
                return LRESULT(0);
            }
            let mut bounds = RECT::default();
            if GetWindowRect(hwnd, &mut bounds).is_err() || !point_in_rect(point, bounds) {
                return LRESULT(0);
            }
            if let Ok(menu) = CreatePopupMenu() {
                let open: Vec<u16> = "Открыть M4Dash\0".encode_utf16().collect();
                let exit: Vec<u16> = "Выход\0".encode_utf16().collect();
                let _ = AppendMenuW(menu, MF_STRING, 1, PCWSTR(open.as_ptr()));
                let _ = AppendMenuW(menu, MF_STRING, 2, PCWSTR(exit.as_ptr()));
                let selected = TrackPopupMenu(
                    menu,
                    TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                    point.x,
                    point.y,
                    None,
                    hwnd,
                    None,
                )
                .0;
                let _ = DestroyMenu(menu);
                match selected {
                    1 => TASKBAR_ACTION.store(1, Ordering::Release),
                    2 => TASKBAR_ACTION.store(2, Ordering::Release),
                    _ => {}
                }
            }
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            let mut paint = windows::Win32::Graphics::Gdi::PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut paint);
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            let transparent_brush = CreateSolidBrush(COLORREF(1));
            let _ = FillRect(hdc, &rect, transparent_brush);
            let _ = DeleteObject(transparent_brush.into());

            let point_size = f32::from_bits(FONT_SIZE_BITS.load(Ordering::Relaxed));
            let height = -((point_size * 96.0 / 72.0).round() as i32).max(8);
            let face = FONT_NAME
                .lock()
                .map(|s| s.clone())
                .unwrap_or_else(|_| "Segoe UI".to_string());
            let face_wide: Vec<u16> = format!("{face}\0").encode_utf16().collect();
            let font = CreateFontW(
                height,
                0,
                0,
                0,
                FW_BOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                DEFAULT_QUALITY,
                VARIABLE_PITCH.0 as u32,
                PCWSTR(face_wide.as_ptr()),
            );
            let old_font = SelectObject(hdc, font.into());
            let rgb = TEXT_RGB.load(Ordering::Relaxed);
            let _ = SetTextColor(hdc, COLORREF(rgb));
            let _ = SetBkMode(hdc, BACKGROUND_MODE(TRANSPARENT.0));

            if let Ok(columns) = DRAW_COLUMNS.lock() {
                if !columns.is_empty() {
                    let spacing = (COLUMN_SPACING_PX.load(Ordering::Relaxed) as i32).max(1);
                    let widths: Vec<i32> = columns
                        .iter()
                        .map(|(_, _, width)| measure_text(hdc, &"0".repeat(usize::from(*width))))
                        .collect();
                    let total_width = group_layout_width(&widths, spacing);
                    let content_right = rect.right;
                    let mut x = (content_right - total_width).max(OVERLAY_INSET_PX);
                    let half = (rect.bottom - rect.top) / 2;
                    let divider_brush = CreateSolidBrush(GROUP_DIVIDER_RGB);
                    for ((top, bottom, _), width) in columns.iter().zip(widths.iter()) {
                        for (row_index, line) in [top, bottom].iter().enumerate() {
                            // DrawTextW may dereference the pointer even with a zero
                            // count; an empty Vec supplies a dangling pointer.
                            if line.is_empty() || x >= content_right - 1 {
                                continue;
                            }
                            let mut wide: Vec<u16> = line.encode_utf16().collect();
                            let mut row = RECT {
                                left: x,
                                top: row_index as i32 * half,
                                right: (x + *width).min(content_right - 1),
                                bottom: (row_index as i32 + 1) * half,
                            };
                            let _ = DrawTextW(
                                hdc,
                                &mut wide,
                                &mut row,
                                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                            );
                        }
                        // Every group, including the last, has a right divider.
                        // The same midpoint calculation is used at every spacing.
                        if rect.bottom - rect.top > 12 {
                            let divider_x = x + *width + group_divider_offset(spacing);
                            if divider_x >= rect.left && divider_x < content_right {
                                let divider = RECT {
                                    left: divider_x,
                                    right: divider_x + 1,
                                    top: rect.top + 6,
                                    bottom: rect.bottom - 6,
                                };
                                let _ = FillRect(hdc, &divider, divider_brush);
                            }
                        }
                        x += *width + spacing;
                    }
                    let _ = DeleteObject(divider_brush.into());
                }
            }
            let _ = SelectObject(hdc, old_font);
            let _ = DeleteObject(font.into());
            let _ = EndPaint(hwnd, &paint);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn measure_text(hdc: windows::Win32::Graphics::Gdi::HDC, text: &str) -> i32 {
    if text.is_empty() {
        return 0;
    }
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    let mut bounds = RECT::default();
    let _ = DrawTextW(
        hdc,
        &mut wide,
        &mut bounds,
        DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
    );
    (bounds.right - bounds.left).max(0)
}

#[cfg(test)]
mod overlay_tests {
    use super::*;

    #[test]
    fn right_margin_is_outside_the_window() {
        assert_eq!(overlay_bounds(1920, 400, 1700, 100, 500), Some((1092, 508)));
        assert_eq!(overlay_bounds(1920, 400, 1700, 200, 500), Some((992, 508)));
        assert_eq!(overlay_bounds(1920, 400, 1700, 0, 500), Some((1192, 508)));
    }

    #[test]
    fn constrained_space_never_consumes_the_margin() {
        assert_eq!(overlay_bounds(1000, 500, 900, 200, 500), Some((500, 200)));
        assert_eq!(overlay_bounds(1000, 500, 900, 400, 500), None);
        assert_eq!(overlay_bounds(1000, 500, 900, 100, 0), None);
    }

    #[test]
    fn dividers_follow_gap_midpoint_and_last_pixel_is_window_edge() {
        for spacing in [0, 1, 2, 15, 16, 100] {
            let gap = spacing.max(1);
            let widths = [120, 180, 90];
            let total = group_layout_width(&widths, spacing);
            let mut x = OVERLAY_INSET_PX;
            let right = x + total;
            for (index, width) in widths.iter().enumerate() {
                let divider = x + *width + group_divider_offset(spacing);
                if index + 1 == widths.len() {
                    assert_eq!(divider, right - 1);
                } else {
                    assert_eq!(divider - (x + *width), gap / 2);
                    assert!(divider < x + *width + gap);
                }
                x += *width + gap;
            }
        }
        assert_eq!(group_layout_width(&[], 20), 0);
        assert_eq!(group_layout_width(&[100], 20), 111);
    }

    #[test]
    fn context_menu_bounds_exclude_the_area_after_the_divider() {
        let rect = RECT { left: 100, top: 20, right: 200, bottom: 60 };
        assert!(point_in_rect(POINT { x: 199, y: 30 }, rect));
        assert!(!point_in_rect(POINT { x: 200, y: 30 }, rect));
        assert!(!point_in_rect(POINT { x: 250, y: 30 }, rect));
    }
}
