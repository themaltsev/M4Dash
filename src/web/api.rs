//! Same-origin HTTP API consumed by the Nuxt frontend and Windows WebView.

use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response, Sse},
    routing::{get, post},
    Json, Router,
};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    net::SocketAddr,
    path::Path,
    sync::{Arc, Mutex, RwLock},
    time::{Duration, Instant},
};
use tokio_stream::wrappers::BroadcastStream;
use tower_http::services::ServeDir;

use crate::{
    config::{DiskPercentMode, Language, LlmProvider, Settings as NativeSettings, SpeedUnit, ThemeMode},
    hardware::{ExtraSnapshot, Snapshot as NativeSnapshot},
};

pub type EventChannel = tokio::sync::broadcast::Sender<ApiEvent>;

#[derive(Clone, Debug)]
pub enum ApiEvent {
    Sensors,
    Llm,
    Settings,
}

pub fn new_event_channel() -> (EventChannel, tokio::sync::broadcast::Receiver<ApiEvent>) {
    tokio::sync::broadcast::channel(64)
}

pub struct AppState {
    pub snapshot: Arc<RwLock<NativeSnapshot>>,
    pub extra: Arc<RwLock<ExtraSnapshot>>,
    pub llm_snapshot: Arc<RwLock<crate::llm::LlmSnapshot>>,
    pub settings: Arc<RwLock<NativeSettings>>,
    autostart_enabled: Mutex<Option<bool>>,
    pub event_tx: EventChannel,
    pub csrf_token: String,
    pub session_id: String,
    pub started: Instant,
}

#[derive(Clone, Debug, Serialize)]
struct Metric {
    id: String,
    name: String,
    value: Option<f64>,
    unit: String,
}
#[derive(Clone, Debug, Serialize)]
struct Device {
    id: String,
    name: String,
    detail: Option<String>,
    usage_pct: Option<f64>,
    temperature_c: Option<f64>,
    used_bytes: Option<f64>,
    total_bytes: Option<f64>,
    frequency_mhz: Option<f64>,
    threads: Option<f64>,
}
#[derive(Clone, Debug, Serialize)]
struct Disk {
    id: String,
    name: String,
    total_bytes: Option<f64>,
    used_bytes: Option<f64>,
    usage_pct: Option<f64>,
    read_bps: Option<f64>,
    write_bps: Option<f64>,
    kind: String,
    detail: Option<String>,
}
#[derive(Clone, Debug, Serialize)]
struct Network {
    id: String,
    name: String,
    rx_bps: Option<f64>,
    tx_bps: Option<f64>,
}
#[derive(Clone, Debug, Serialize)]
struct Llm {
    available: bool,
    provider: Option<String>,
    model: Option<String>,
    phase: String,
    speed_tps: Option<f64>,
    prefill_last_tps: Option<f64>,
    decode_last_tps: Option<f64>,
    progress_pct: Option<f64>,
    context_used: Option<f64>,
    context_total: Option<f64>,
    prompt_tokens: Option<f64>,
    completion_tokens: Option<f64>,
    cached_tokens: Option<f64>,
    vram_used_bytes: Option<f64>,
    vram_total_bytes: Option<f64>,
    device: Option<String>,
    backend: Option<String>,
    requests: Vec<crate::llm::LlmRequest>,
}
#[derive(Clone, Debug, Serialize)]
struct FrontSnapshot {
    timestamp_ms: u128,
    cpu: Option<Device>,
    gpu: Option<Device>,
    ram: Option<Device>,
    motherboard: Option<serde_json::Value>,
    fans: Vec<Metric>,
    disks: Vec<Disk>,
    networks: Vec<Network>,
    llm: Option<Llm>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sensor_provider_error: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct FrontSettings {
    theme: String,
    accent: String,
    opacity: f32,
    blur: f32,
    glow: f32,
    language: String,
    refresh_ms: u64,
    show_taskbar: bool,
    autostart: bool,
    #[serde(default = "default_check_updates_on_start")]
    check_updates_on_start: bool,
    font_family: String,
    font_size: f32,
    #[serde(default)]
    custom_fonts: BTreeMap<String, String>,
    text_color: String,
    column_spacing: u16,
    #[serde(default = "default_taskbar_right_margin")]
    taskbar_right_margin: u16,
    groups: Vec<FrontGroup>,
    enabled: BTreeMap<String, bool>,
    aliases: BTreeMap<String, String>,
    units: BTreeMap<String, String>,
    #[serde(default)]
    disk_percent_modes: BTreeMap<String, DiskPercentMode>,
    llm_provider: String,
    llm_api: String,
    strata_api: String,
    llama_cpp_api: String,
    ollama_api: String,
    lms_path: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct FrontGroup {
    id: String,
    name: String,
    top: String,
    bottom: String,
    width: u16,
}

fn language_to_code(language: Language) -> &'static str {
    match language {
        Language::Russian => "ru",
        Language::English => "en",
        Language::PortugueseBrazil => "pt-BR",
        Language::Persian => "fa",
        Language::Spanish => "es",
        Language::French => "fr",
        Language::Italian => "it",
        Language::Chinese => "zh-CN",
    }
}

fn language_from_code(code: &str) -> Result<Language, String> {
    match code {
        "ru" => Ok(Language::Russian),
        "en" => Ok(Language::English),
        "pt-BR" | "pt-br" => Ok(Language::PortugueseBrazil),
        "fa" => Ok(Language::Persian),
        "es" => Ok(Language::Spanish),
        "fr" => Ok(Language::French),
        "it" => Ok(Language::Italian),
        "zh-CN" | "zh-cn" => Ok(Language::Chinese),
        _ => Err("Неподдерживаемый язык frontend".into()),
    }
}

#[derive(Serialize)]
struct Status {
    version: &'static str,
    platform: &'static str,
    hostname: String,
    architecture: &'static str,
    uptime_s: Option<u64>,
    capabilities: Capabilities,
    metric_options: Vec<OptionItem>,
    translations: BTreeMap<String, BTreeMap<String, String>>,
}
#[derive(Serialize)]
struct Capabilities {
    taskbar: bool,
    autostart: bool,
    updates: bool,
}
#[derive(Serialize)]
struct OptionItem {
    id: String,
    label: String,
}
#[derive(Deserialize)]
struct SaveRequest {
    settings: FrontSettings,
    revision: String,
}

fn default_check_updates_on_start() -> bool {
    true
}

fn default_taskbar_right_margin() -> u16 {
    100
}

fn finite_f32(v: f32) -> Option<f64> {
    v.is_finite().then_some(v as f64)
}
fn hex(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}
fn parse_hex(value: &str) -> Option<[u8; 3]> {
    let s = value.strip_prefix('#')?;
    if s.len() != 6 {
        return None;
    }
    Some([
        u8::from_str_radix(&s[0..2], 16).ok()?,
        u8::from_str_radix(&s[2..4], 16).ok()?,
        u8::from_str_radix(&s[4..6], 16).ok()?,
    ])
}
fn phase_name(phase: crate::llm::LlmPhase) -> &'static str {
    use crate::llm::LlmPhase::*;
    match phase {
        Pp => "prefill",
        Tg => "decode",
        Loading => "loading",
        Preparing => "preparing",
        Idle => "idle",
        Unloading => "unloading",
        Offline => "offline",
        NoModel => "no-model",
        Unknown => "unknown",
    }
}

fn combined_disk_metric(id: &str) -> Option<(String, String)> {
    let (disk, direction) = id.strip_prefix("disk:")?.rsplit_once(':')?;
    matches!(direction, "read" | "write").then(|| (disk.to_string(), direction.to_string()))
}

fn front_snapshot(
    s: &NativeSnapshot,
    e: &ExtraSnapshot,
    l: &crate::llm::LlmSnapshot,
) -> FrontSnapshot {
    #[cfg(windows)]
    let cpu_frequency_mhz = e.cpu_frequency_mhz.and_then(finite_f32);
    #[cfg(windows)]
    let cpu_frequency_label = cpu_frequency_mhz.map(|_| "Средняя частота ядер".to_owned());
    #[cfg(not(windows))]
    let cpu_frequency_mhz = Some(s.cpu_frequency_mhz as f64);
    #[cfg(not(windows))]
    let cpu_frequency_label = None;
    let cpu = Some(Device {
        id: "cpu".into(),
        name: if s.cpu_name.is_empty() {
            "CPU".into()
        } else {
            s.cpu_name.clone()
        },
        detail: cpu_frequency_label,
        usage_pct: finite_f32(s.cpu_usage),
        temperature_c: e.cpu_temperature_c.and_then(finite_f32),
        used_bytes: None,
        total_bytes: None,
        frequency_mhz: cpu_frequency_mhz,
        threads: Some(s.cpu_threads as f64),
    });
    let gpu = s.gpu_name.as_ref().map(|name| Device {
        id: "gpu".into(),
        name: name.clone(),
        detail: None,
        usage_pct: s.gpu_utilization_pct.map(|v| v as f64),
        temperature_c: s.gpu_temp_c.map(|v| v as f64),
        used_bytes: s.vram_used_mib.map(|v| v as f64 * 1_048_576.0),
        total_bytes: s.vram_total_mib.map(|v| v as f64 * 1_048_576.0),
        frequency_mhz: None,
        threads: None,
    });
    let ram = Some(Device {
        id: "ram".into(),
        name: if e.memory_modules.is_empty() {
            "RAM".into()
        } else {
            // Preserve first-seen order; group identical part numbers.
            let mut grouped: Vec<(String, usize)> = Vec::new();
            for name in &e.memory_modules {
                let name = name.trim();
                if name.is_empty() { continue; }
                if let Some((_, count)) = grouped.iter_mut().find(|(part, _)| part.eq_ignore_ascii_case(name)) {
                    *count += 1;
                } else {
                    grouped.push((name.to_owned(), 1));
                }
            }
            if grouped.is_empty() { "RAM".into() } else {
                grouped.into_iter().map(|(part, count)| {
                    if count > 1 { format!("{part} ×{count}") } else { part }
                }).collect::<Vec<_>>().join("\n")
            }
        },
        detail: e.memory_type.clone(),
        usage_pct: if s.ram_total_bytes > 0 {
            Some(s.ram_used_bytes as f64 * 100.0 / s.ram_total_bytes as f64)
        } else {
            None
        },
        temperature_c: None,
        used_bytes: Some(s.ram_used_bytes as f64),
        total_bytes: Some(s.ram_total_bytes as f64),
        frequency_mhz: e.memory_speed_mhz.map(|v| v as f64),
        threads: None,
    });
    let mut fans = Vec::new();
    let mut board_sensors = Vec::new();
    for sensor in &e.motherboard_sensors {
        let id = format!("board-sensor:{}:{}", sensor.kind, sensor.name);
        let metric = Metric {
            id,
            name: sensor.name.clone(),
            value: finite_f32(sensor.value),
            unit: if sensor.kind.to_ascii_lowercase().contains("temp") {
                "°C".into()
            } else if sensor.kind.to_ascii_lowercase().contains("fan") {
                "RPM".into()
            } else {
                "".into()
            },
        };
        if sensor.kind.to_ascii_lowercase().contains("fan") {
            fans.push(metric);
        } else {
            board_sensors.push(metric);
        }
    }
    let motherboard = e
        .motherboard_name
        .as_ref()
        .map(|name| serde_json::json!({"name":name,"sensors":board_sensors}));
    let disks = s
        .disks
        .iter()
        .map(|d| Disk {
            id: d.id.clone(),
            name: d.name.clone(),
            total_bytes: Some(d.total_bytes as f64),
            used_bytes: d.used_bytes.map(|v| v as f64),
            usage_pct: d.usage_pct(),
            read_bps: Some(d.read_bytes_per_sec as f64),
            write_bps: Some(d.written_bytes_per_sec as f64),
            kind: "local".into(),
            detail: None,
        })
        .chain(e.network_disks.iter().map(|d| Disk {
            id: d.id.clone(),
            name: d.name.clone(),
            total_bytes: d.total_bytes,
            used_bytes: d.used_bytes,
            usage_pct: match (d.used_bytes, d.total_bytes) {
                (Some(used), Some(total)) if total > 0.0 => Some(used * 100.0 / total),
                _ => None,
            },
            read_bps: None,
            write_bps: None,
            kind: "network".into(),
            detail: Some(d.path.clone()),
        }))
        .collect();
    let networks = s
        .networks
        .iter()
        .map(|n| Network {
            id: n.name.clone(),
            name: n.name.clone(),
            rx_bps: Some(n.received_bytes_per_sec as f64),
            tx_bps: Some(n.sent_bytes_per_sec as f64),
        })
        .collect();
    let llm = Some(Llm {
        available: l.server_available,
        provider: l.provider.clone(),
        model: l.model.clone(),
        phase: phase_name(l.phase).into(),
        speed_tps: l.speed_tps.and_then(finite_f32),
        prefill_last_tps: l.prefill_tps.and_then(finite_f32),
        decode_last_tps: l.decode_tps.or(l.final_speed_tps).and_then(finite_f32),
        progress_pct: l.progress_pct.and_then(finite_f32),
        context_used: l.ctx_used.map(|v| v as f64),
        context_total: l.ctx_total.map(|v| v as f64),
        prompt_tokens: l.tokens_prompt.map(|v| v as f64),
        completion_tokens: l.tokens_decoded.map(|v| v as f64),
        cached_tokens: l.cached_tokens.map(|v| v as f64),
        vram_used_bytes: l.vram_used.map(|v| v as f64),
        vram_total_bytes: l.vram_total.map(|v| v as f64),
        device: l.device.clone(),
        backend: None,
        requests: l.requests.clone(),
    });
    FrontSnapshot {
        timestamp_ms: s.sampled_unix_ms,
        cpu,
        gpu,
        ram,
        motherboard,
        fans,
        disks,
        networks,
        llm,
        sensor_provider_error: e.provider_error.clone(),
    }
}

fn front_settings(s: &NativeSettings, autostart_enabled: bool) -> FrontSettings {
    let mut enabled = BTreeMap::new();
    enabled.insert("cpu".into(), s.show_cpu);
    enabled.insert("gpu".into(), s.show_gpu);
    enabled.insert("ram".into(), s.show_ram);
    enabled.insert("motherboard".into(), s.show_motherboard);
    enabled.insert("llm".into(), s.show_llm);
    for (id, v) in &s.disk_visibility {
        enabled.insert(format!("disk:{id}:rw"), *v);
        enabled.insert(format!("disk:{id}:read"), *v);
        enabled.insert(format!("disk:{id}:write"), *v);
    }
    for (id, v) in &s.network_visibility {
        enabled.insert(format!("network:{id}:rx"), *v);
        enabled.insert(format!("network:{id}:tx"), *v);
    }
    for (id, v) in &s.motherboard_sensor_visibility {
        enabled.insert(id.clone(), *v);
    }
    let groups = s
        .layout_groups
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let first = combined_disk_metric(&g.first);
            let second = combined_disk_metric(&g.second);
            let (top, bottom) = match (&first, &second) {
                (Some((first_id, first_dir)), Some((second_id, second_dir)))
                    if first_id == second_id
                        && first_dir != second_dir
                        && matches!(first_dir.as_str(), "read" | "write")
                        && matches!(second_dir.as_str(), "read" | "write") =>
                {
                    (format!("disk:{first_id}:rw"), String::new())
                }
                _ => (
                    first
                        .map(|(id, _)| format!("disk:{id}:rw"))
                        .unwrap_or_else(|| g.first.clone()),
                    second
                        .map(|(id, _)| format!("disk:{id}:rw"))
                        .unwrap_or_else(|| g.second.clone()),
                ),
            };
            FrontGroup {
                id: if g.id.is_empty() {
                    format!("group-{}", i + 1)
                } else {
                    g.id.clone()
                },
                name: if g.name.is_empty() {
                    format!("Group {}", i + 1)
                } else {
                    g.name.clone()
                },
                top,
                bottom,
                width: (g.width_chars as u16 * 8).clamp(40, 600),
            }
        })
        .collect();
    let mut units = BTreeMap::new();
    let speed_label = |u: SpeedUnit| match u {
        SpeedUnit::MegaBytesPerSecond => "MB/s",
        SpeedUnit::MegaBitsPerSecond => "Mbit/s",
    };
    units.insert("network".into(), speed_label(s.network_speed_unit).into());
    for (id, u) in &s.disk_speed_units {
        units.insert(format!("disk:{id}"), speed_label(*u).into());
    }
    FrontSettings {
        theme: match s.theme_mode {
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
            ThemeMode::System => "system",
        }
        .into(),
        accent: hex(s.accent_color),
        opacity: s.surface_opacity,
        blur: s.web_blur,
        glow: s.glass_intensity,
        language: language_to_code(s.language).into(),
        refresh_ms: s.refresh_ms,
        show_taskbar: s.show_taskbar,
        autostart: autostart_enabled,
        check_updates_on_start: s.check_updates_on_start,
        font_family: s.font_family.clone(),
        font_size: s.font_size,
        custom_fonts: s.custom_fonts.clone(),
        text_color: hex(s.text_color),
        column_spacing: s.column_spacing_px,
        taskbar_right_margin: s.taskbar_right_margin_px,
        groups,
        enabled,
        aliases: s
            .custom_names
            .iter()
            .filter(|(id, _)| {
                !id.starts_with("network:") && !s.network_visibility.contains_key(*id)
            })
            .map(|(id, value)| (id.clone(), value.clone()))
            .collect(),
        units,
        disk_percent_modes: s.disk_percent_modes.clone(),
        llm_provider: match s.llm_provider {
            LlmProvider::Automatic => "automatic",
            LlmProvider::LmStudio => "lmstudio",
            LlmProvider::RustingStrata => "rustingstrata",
            LlmProvider::LlamaCpp => "llamacpp",
            LlmProvider::Ollama => "ollama",
        }
        .into(),
        llm_api: s.llm_api.clone(),
        strata_api: s.strata_api.clone(),
        llama_cpp_api: s.llama_cpp_api.clone(),
        ollama_api: s.ollama_api.clone(),
        lms_path: s.lms_path.clone(),
    }
}

fn apply_front_settings(native: &mut NativeSettings, front: &FrontSettings) -> Result<(), String> {
    native.theme_mode = match front.theme.as_str() {
        "dark" => ThemeMode::Dark,
        "light" => ThemeMode::Light,
        "system" => ThemeMode::System,
        _ => return Err("Некорректная тема".into()),
    };
    native.accent_color = parse_hex(&front.accent).ok_or("Некорректный accent HEX")?;
    native.text_color = parse_hex(&front.text_color).ok_or("Некорректный цвет текста")?;
    native.surface_opacity = front.opacity.clamp(0.55, 1.0);
    native.web_blur = front.blur.clamp(0.0, 32.0);
    native.glass_intensity = front.glow.clamp(0.0, 1.0);
    native.language = language_from_code(&front.language)?;
    native.refresh_ms = front.refresh_ms.clamp(100, 10_000);
    native.show_taskbar = front.show_taskbar;
    native.check_updates_on_start = front.check_updates_on_start;
    native.font_family = front.font_family.chars().take(80).collect();
    native.font_size = front.font_size.clamp(8.0, 24.0);
    native.column_spacing_px = front.column_spacing.clamp(0, 100);
    native.taskbar_right_margin_px = front.taskbar_right_margin.clamp(0, 400);
    native.llm_provider = match front.llm_provider.as_str() {
        "automatic" => LlmProvider::Automatic,
        "lmstudio" => LlmProvider::LmStudio,
        "rustingstrata" => LlmProvider::RustingStrata,
        "llamacpp" => LlmProvider::LlamaCpp,
        "ollama" => LlmProvider::Ollama,
        _ => return Err("Некорректный LLM provider".into()),
    };
    for (key, value) in [
        ("LM Studio API", &front.llm_api),
        ("RustingStrata API", &front.strata_api),
        ("llama.cpp API", &front.llama_cpp_api),
        ("Ollama API", &front.ollama_api),
    ] {
        if !value.starts_with("http://127.0.0.1:") && !value.starts_with("http://localhost:") {
            return Err(format!("{key}: разрешены только localhost адреса"));
        }
    }
    native.llm_api = front.llm_api.chars().take(512).collect();
    native.strata_api = front.strata_api.chars().take(512).collect();
    native.llama_cpp_api = front.llama_cpp_api.chars().take(512).collect();
    native.ollama_api = front.ollama_api.chars().take(512).collect();
    native.lms_path = front.lms_path.chars().take(1024).collect();
    native.custom_names = front
        .aliases
        .iter()
        .filter(|(id, v)| {
            v.len() <= 256
                && !id.starts_with("network:")
                && !native.network_visibility.contains_key(*id)
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    native.show_cpu = front.enabled.get("cpu").copied().unwrap_or(native.show_cpu);
    native.show_gpu = front.enabled.get("gpu").copied().unwrap_or(native.show_gpu);
    native.show_ram = front.enabled.get("ram").copied().unwrap_or(native.show_ram);
    native.show_motherboard = front
        .enabled
        .get("motherboard")
        .copied()
        .unwrap_or(native.show_motherboard);
    native.show_llm = front.enabled.get("llm").copied().unwrap_or(native.show_llm);
    native.show_disks = front
        .enabled
        .iter()
        .filter(|(k, _)| k.starts_with("disk:"))
        .all(|(_, v)| *v);
    native.show_network = front
        .enabled
        .iter()
        .filter(|(k, _)| k.starts_with("network:"))
        .all(|(_, v)| *v);
    for (id, value) in &front.enabled {
        if let Some(rest) = id.strip_prefix("disk:") {
            if let Some((disk, _)) = rest.rsplit_once(':') {
                native.disk_visibility.insert(disk.into(), *value);
            }
        } else if let Some(rest) = id.strip_prefix("network:") {
            if let Some((network, _)) = rest.rsplit_once(':') {
                native.network_visibility.insert(network.into(), *value);
            } else {
                native.network_visibility.insert(rest.into(), *value);
            }
        } else if !["cpu", "gpu", "ram", "llm", "motherboard"].contains(&id.as_str()) {
            native
                .motherboard_sensor_visibility
                .insert(id.clone(), *value);
        }
    }
    native.layout_groups = front
        .groups
        .iter()
        .take(24)
        .enumerate()
        .map(|(i, g)| crate::config::LayoutGroup {
            id: if g.id.is_empty() {
                format!("group-{}", i + 1)
            } else {
                g.id.chars().take(80).collect()
            },
            name: g.name.chars().take(80).collect(),
            first: g.top.chars().take(256).collect(),
            second: g.bottom.chars().take(256).collect(),
            width_chars: (g.width.clamp(40, 600) / 8).clamp(5, 75),
        })
        .collect();
    native.taskbar_order = (0..native.layout_groups.len())
        .map(|index| format!("group:{index}"))
        .collect();
    native.disk_percent_modes.extend(front.disk_percent_modes.iter().map(|(id, mode)| (id.clone(), *mode)));
    for (key, value) in &front.units {
        let unit = match value.as_str() {
            "Mbit/s" => SpeedUnit::MegaBitsPerSecond,
            _ => SpeedUnit::MegaBytesPerSecond,
        };
        if let Some(id) = key.strip_prefix("disk:") {
            native.disk_speed_units.insert(id.into(), unit);
        } else if key == "network" {
            native.network_speed_unit = unit;
        }
    }
    Ok(())
}

fn query_autostart_enabled() -> bool {
    #[cfg(windows)]
    {
        crate::startup::is_enabled()
    }
    #[cfg(not(windows))]
    {
        false
    }
}
fn autostart_enabled(state: &AppState) -> bool {
    let Ok(mut cached) = state.autostart_enabled.lock() else {
        return query_autostart_enabled();
    };
    *cached.get_or_insert_with(query_autostart_enabled)
}
fn cache_autostart_enabled(state: &AppState, enabled: bool) {
    if let Ok(mut cached) = state.autostart_enabled.lock() {
        *cached = Some(enabled);
    }
}
fn set_autostart(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        crate::startup::set_enabled(enabled).map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Ok(())
    }
}
fn random_token() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).map_err(|e| format!("OS random source unavailable: {e}"))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
fn revision(s: &FrontSettings) -> String {
    let bytes = serde_json::to_vec(s).unwrap_or_default();
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn build_router(state: Arc<AppState>) -> Router {
    let api = Router::new()
        .route("/api/v1/session", get(session))
        .route("/api/v1/status", get(status))
        .route("/api/v1/snapshot", get(snapshot))
        .route("/api/v1/settings", get(settings).patch(save_settings))
        .route(
            "/api/v1/fonts",
            post(upload_font).layer(DefaultBodyLimit::max(16 * 1024 * 1024)),
        )
        .route("/api/v1/events", get(events))
        .route("/api/v1/updates/status", get(update_status))
        .route("/api/v1/updates/check", post(check_updates))
        .route("/api/v1/updates/restart", post(restart_update))
        .with_state(state);
    let dist = crate::web::embed::runtime_dist();
    api.fallback_service(ServeDir::new(dist).append_index_html_on_directories(true))
}

pub fn launch_server(state: Arc<AppState>) -> Result<SocketAddr, String> {
    let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(1);
    std::thread::Builder::new()
        .name("m4dash-web-api".into())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
            {
                Ok(r) => r,
                Err(e) => {
                    let _ = ready_tx.send(Err(e.to_string()));
                    return;
                }
            };
            runtime.block_on(async move {
                let addr = SocketAddr::from(([127, 0, 0, 1], 17856));
                let listener = match tokio::net::TcpListener::bind(addr).await {
                    Ok(v) => v,
                    Err(e) => {
                        let _ = ready_tx.send(Err(format!(
                            "Не удалось запустить локальный API на {addr}: {e}"
                        )));
                        return;
                    }
                };
                let _ = ready_tx.send(Ok(listener.local_addr().unwrap_or(addr)));
                if let Err(e) = axum::serve(listener, build_router(state)).await {
                    tracing::error!("M4Dash local API stopped: {e}");
                }
            });
        })
        .map_err(|e| e.to_string())?;
    ready_rx
        .recv_timeout(Duration::from_secs(8))
        .map_err(|_| "Таймаут запуска локального API".to_string())?
}

fn json_response<T: Serialize>(body: T) -> Response {
    let mut response = Json(body).into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}
async fn session(State(s): State<Arc<AppState>>) -> Response {
    let mut r = json_response(serde_json::json!({"csrf_token":s.csrf_token}));
    let cookie = format!(
        "m4dash_session={}; HttpOnly; SameSite=Strict; Path=/",
        s.session_id
    );
    if let Ok(v) = HeaderValue::from_str(&cookie) {
        r.headers_mut().insert(header::SET_COOKIE, v);
    }
    r
}
async fn status(State(s): State<Arc<AppState>>) -> Response {
    let snapshot = s.snapshot.read().ok();
    let extra = s.extra.read().ok();
    let mut opts = vec![
        OptionItem {
            id: "cpu".into(),
            label: "CPU".into(),
        },
        OptionItem {
            id: "ram".into(),
            label: "RAM".into(),
        },
        OptionItem {
            id: "llm".into(),
            label: "LLM".into(),
        },
    ];
    opts.push(OptionItem {
        id: "network:rx".into(),
        label: "Сеть · Получено · всего".into(),
    });
    opts.push(OptionItem {
        id: "network:tx".into(),
        label: "Сеть · Отправлено · всего".into(),
    });
    if snapshot.as_ref().is_some_and(|x| x.gpu_name.is_some()) {
        opts.push(OptionItem {
            id: "gpu".into(),
            label: "GPU".into(),
        });
    }
    if let Some(snap) = snapshot.as_ref() {
        for d in &snap.disks {
            opts.push(OptionItem {
                id: format!("disk:{}:rw", d.id),
                label: format!("{} · Чтение / запись", d.name),
            });
        }
        for n in &snap.networks {
            let id = n.name.clone();
            opts.push(OptionItem {
                id: format!("network:{id}:rx"),
                label: format!("{} · RX", n.name),
            });
            opts.push(OptionItem {
                id: format!("network:{id}:tx"),
                label: format!("{} · TX", n.name),
            });
        }
    }
    if let Some(x) = extra.as_ref() {
        for sensor in &x.motherboard_sensors {
            opts.push(OptionItem {
                id: format!("board-sensor:{}:{}", sensor.kind, sensor.name),
                label: sensor.name.clone(),
            });
        }
    }
    let st = Status {
        version: env!("CARGO_PKG_VERSION"),
        platform: "windows",
        hostname: std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Windows PC".into()),
        architecture: std::env::consts::ARCH,
        uptime_s: Some(s.started.elapsed().as_secs()),
        capabilities: Capabilities {
            taskbar: true,
            autostart: true,
            updates: true,
        },
        metric_options: opts,
        translations: crate::i18n::catalogs(),
    };
    json_response(st)
}
async fn snapshot(State(s): State<Arc<AppState>>) -> Response {
    let (Ok(sn), Ok(ex), Ok(llm)) = (s.snapshot.read(), s.extra.read(), s.llm_snapshot.read())
    else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "state unavailable").into_response();
    };
    json_response(front_snapshot(&sn, &ex, &llm))
}
async fn settings(State(s): State<Arc<AppState>>) -> Response {
    let Ok(native) = s.settings.read() else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "settings unavailable").into_response();
    };
    let model = front_settings(&native, autostart_enabled(&s));
    let rev = revision(&model);
    json_response(serde_json::json!({"settings":model,"revision":rev}))
}
fn authorized(headers: &HeaderMap, state: &AppState) -> bool {
    let expected_origin = "http://127.0.0.1:17856";
    if headers
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|origin| origin != expected_origin)
    {
        return false;
    }
    let cookie_ok = headers
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|c| {
            c.split(';')
                .any(|p| p.trim() == format!("m4dash_session={}", state.session_id))
        });
    let csrf_ok = headers
        .get("x-csrf-token")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v == state.csrf_token);
    cookie_ok && csrf_ok
}
async fn save_settings(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(request): Json<SaveRequest>,
) -> Response {
    if !authorized(&headers, &s) {
        return (StatusCode::FORBIDDEN, "CSRF/session validation failed").into_response();
    }
    let Ok(mut native) = s.settings.write() else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "settings unavailable").into_response();
    };
    let current_autostart = autostart_enabled(&s);
    let current = front_settings(&native, current_autostart);
    let current_revision = revision(&current);
    if request.revision != current_revision {
        return (
            StatusCode::CONFLICT,
            "Настройки уже изменились в другом окне. Обновите страницу.",
        )
            .into_response();
    }
    let old_autostart = current_autostart;
    let mut next = native.clone();
    if let Err(e) = apply_front_settings(&mut next, &request.settings) {
        return (StatusCode::BAD_REQUEST, e).into_response();
    }
    if request.settings.autostart != old_autostart {
        if let Err(e) = set_autostart(request.settings.autostart) {
            return (StatusCode::INTERNAL_SERVER_ERROR, e).into_response();
        }
        cache_autostart_enabled(&s, request.settings.autostart);
    }
    if let Err(e) = next.save() {
        if request.settings.autostart != old_autostart && set_autostart(old_autostart).is_ok() {
            cache_autostart_enabled(&s, old_autostart);
        }
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Не удалось сохранить settings.json: {e}"),
        )
            .into_response();
    }
    *native = next;
    let result = front_settings(&native, autostart_enabled(&s));
    let rev = revision(&result);
    let _ = s.event_tx.send(ApiEvent::Settings);
    json_response(serde_json::json!({"settings":result,"revision":rev}))
}

#[derive(Deserialize)]
struct FontUploadQuery {
    filename: String,
}

async fn upload_font(
    State(s): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<FontUploadQuery>,
    bytes: Bytes,
) -> Response {
    if !authorized(&headers, &s) {
        return (StatusCode::FORBIDDEN, "CSRF/session validation failed").into_response();
    }
    if bytes.is_empty() {
        return (StatusCode::BAD_REQUEST, "Файл шрифта пуст").into_response();
    }
    let extension = Path::new(&query.filename)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if extension != "ttf" && extension != "otf" {
        return (
            StatusCode::BAD_REQUEST,
            "Поддерживаются только файлы TTF и OTF",
        )
            .into_response();
    }
    let face = match ttf_parser::Face::parse(bytes.as_ref(), 0) {
        Ok(face) => face,
        Err(error) => {
            return (
                StatusCode::BAD_REQUEST,
                format!("Файл шрифта повреждён или не поддерживается: {error:?}"),
            )
                .into_response();
        }
    };
    let Some(family) = face
        .names()
        .into_iter()
        .filter(|name| {
            name.name_id == ttf_parser::name_id::TYPOGRAPHIC_FAMILY
                || name.name_id == ttf_parser::name_id::FAMILY
        })
        .find_map(|name| name.to_string())
        .map(|name| name.trim().chars().take(80).collect::<String>())
        .filter(|name| !name.is_empty())
    else {
        return (
            StatusCode::BAD_REQUEST,
            "В файле не найдено имя семейства шрифта",
        )
            .into_response();
    };
    let stem = Path::new(&query.filename)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("custom-font");
    let safe_stem = stem
        .chars()
        .filter(|value| value.is_ascii_alphanumeric() || matches!(value, '-' | '_' | '.'))
        .take(80)
        .collect::<String>()
        .trim_matches('.')
        .to_owned();
    let stem = if safe_stem.is_empty() {
        "custom-font"
    } else {
        &safe_stem
    };
    let directory = match NativeSettings::data_dir() {
        Ok(path) => path.join("fonts"),
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    if let Err(error) = std::fs::create_dir_all(&directory) {
        return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response();
    }
    let mut filename = format!("{stem}.{extension}");
    let mut suffix = 2;
    while directory.join(&filename).exists() {
        filename = format!("{stem}-{suffix}.{extension}");
        suffix += 1;
    }
    let path = directory.join(&filename);
    if let Err(error) = std::fs::write(&path, bytes.as_ref()) {
        return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response();
    }
    let Ok(mut settings) = s.settings.write() else {
        let _ = std::fs::remove_file(&path);
        return (StatusCode::INTERNAL_SERVER_ERROR, "settings unavailable").into_response();
    };
    let mut next = settings.clone();
    next.custom_fonts.insert(family.clone(), filename);
    if let Err(error) = next.save() {
        let _ = std::fs::remove_file(&path);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Не удалось сохранить settings.json: {error}"),
        )
            .into_response();
    }
    *settings = next;
    let model = front_settings(&settings, autostart_enabled(&s));
    let revision = revision(&model);
    let _ = s.event_tx.send(ApiEvent::Settings);
    json_response(serde_json::json!({"family":family,"settings":model,"revision":revision}))
}

async fn events(State(s): State<Arc<AppState>>) -> Response {
    let receiver = s.event_tx.subscribe();
    let state = s.clone();
    let stream = BroadcastStream::new(receiver).filter_map(move |_| {
        let state = state.clone();
        async move {
            let (Ok(sn), Ok(ex), Ok(llm)) = (
                state.snapshot.read(),
                state.extra.read(),
                state.llm_snapshot.read(),
            ) else {
                return None;
            };
            let data = serde_json::to_string(&front_snapshot(&sn, &ex, &llm)).ok()?;
            Some(Ok::<_, std::convert::Infallible>(
                axum::response::sse::Event::default().data(data),
            ))
        }
    });
    let mut response = Sse::new(stream)
        .keep_alive(
            axum::response::sse::KeepAlive::new()
                .interval(Duration::from_secs(15))
                .text("keepalive"),
        )
        .into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
        .headers_mut()
        .insert("x-accel-buffering", HeaderValue::from_static("no"));
    response
}
async fn update_status() -> Response {
    match crate::updater::status() {
        crate::updater::UpdateStatus::Downloading(version) => json_response(serde_json::json!({
            "state": "downloading",
            "version": version,
            "progress_pct": crate::updater::download_progress_pct(),
        })),
        status => json_response(status),
    }
}

async fn check_updates(State(s): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if !authorized(&headers, &s) {
        return (StatusCode::FORBIDDEN, "CSRF/session validation failed").into_response();
    }
    crate::updater::check_now();
    (
        StatusCode::ACCEPTED,
        Json(serde_json::json!({"message":"Проверка обновлений запущена"})),
    )
        .into_response()
}

async fn restart_update(State(s): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if !authorized(&headers, &s) {
        return (StatusCode::FORBIDDEN, "CSRF/session validation failed").into_response();
    }
    match crate::updater::restart_and_update() {
        Ok(()) => json_response(
            serde_json::json!({"message":"M4Dash перезапускается для установки обновления"}),
        ),
        Err(error) => (
            StatusCode::CONFLICT,
            Json(serde_json::json!({"message":error.to_string()})),
        )
            .into_response(),
    }
}

pub fn new_state(
    snapshot: Arc<RwLock<NativeSnapshot>>,
    extra: Arc<RwLock<ExtraSnapshot>>,
    llm_snapshot: Arc<RwLock<crate::llm::LlmSnapshot>>,
    settings: Arc<RwLock<NativeSettings>>,
    event_tx: EventChannel,
) -> Result<Arc<AppState>, String> {
    Ok(Arc::new(AppState {
        snapshot,
        extra,
        llm_snapshot,
        autostart_enabled: Mutex::new(None),
        settings,
        event_tx,
        csrf_token: random_token()?,
        session_id: random_token()?,
        started: Instant::now(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{to_bytes, Body},
        http::Request,
    };
    use tower::ServiceExt;

    fn test_state() -> Arc<AppState> {
        let (event_tx, _) = new_event_channel();
        new_state(
            Arc::new(RwLock::new(NativeSnapshot::default())),
            Arc::new(RwLock::new(ExtraSnapshot::default())),
            Arc::new(RwLock::new(crate::llm::LlmSnapshot::default())),
            Arc::new(RwLock::new(NativeSettings::default())),
            event_tx,
        )
        .unwrap()
    }

    #[test]
    fn frontend_language_setting_round_trips_all_supported_languages() {
        let mut native = NativeSettings::default();
        let mut front = front_settings(&native, false);
        for language in Language::ALL {
            let code = language_to_code(language);
            front.language = code.into();
            apply_front_settings(&mut native, &front).unwrap();
            assert_eq!(native.language, language);
            assert_eq!(front_settings(&native, false).language, code);
        }
        assert_eq!(
            language_from_code("pt-br").unwrap(),
            Language::PortugueseBrazil
        );
        assert_eq!(language_from_code("zh-cn").unwrap(), Language::Chinese);
        assert!(language_from_code("xx").is_err());
    }

    #[test]
    fn disk_percent_modes_round_trip_independently_and_default_to_used() {
        let mut native = NativeSettings::default();
        let mut front = front_settings(&native, false);
        assert!(front.disk_percent_modes.is_empty());
        front.disk_percent_modes.insert("disk-a".into(), DiskPercentMode::Free);
        front.disk_percent_modes.insert("disk-b".into(), DiskPercentMode::Used);
        apply_front_settings(&mut native, &front).unwrap();
        let restored: NativeSettings = serde_json::from_str(&serde_json::to_string(&native).unwrap()).unwrap();
        let modes = front_settings(&restored, false).disk_percent_modes;
        assert_eq!(modes.get("disk-a"), Some(&DiskPercentMode::Free));
        assert_eq!(modes.get("disk-b"), Some(&DiskPercentMode::Used));
        assert_eq!(modes.get("missing").copied().unwrap_or_default(), DiskPercentMode::Used);
        assert_eq!(DiskPercentMode::Free.value(66.0), 34.0);
    }

    #[tokio::test]
    async fn lhm_power_shell_sample_reaches_snapshot_api() {
        let state = test_state();
        let line = r#"{"cpuTemperatureC":52.75,"cpuTemperatureSensor":"Core (Tctl/Tdie)","cpuFrequencyMhz":4177.0,"networkDisks":[],"memoryModules":["test-module"],"memoryType":"DDR4","memorySpeedMhz":3600,"cpuName":"Test CPU","motherboardName":"Gigabyte B550 GAMING X V2","motherboardSensors":[{"name":"System 1","kind":"Temperature","value":31.5},{"name":"CPU Fan","kind":"Fan","value":875.0}],"providerError":null}"#;
        *state.extra.write().unwrap() = crate::hardware::parse_lhm_sample(line).unwrap();
        let router = build_router(state);
        let response = router
            .oneshot(
                Request::builder()
                    .uri("/api/v1/snapshot")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let json: serde_json::Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(json["cpu"]["temperature_c"], 52.75);
        assert_eq!(json["motherboard"]["name"], "Gigabyte B550 GAMING X V2");
        assert_eq!(json["motherboard"]["sensors"].as_array().unwrap().len(), 1);
        assert_eq!(json["motherboard"]["sensors"][0]["value"], 31.5);
        assert_eq!(json["fans"].as_array().unwrap().len(), 1);
        assert_eq!(json["fans"][0]["value"], 875.0);
        assert!(json.get("sensor_provider_error").is_none());
    }

    #[tokio::test]
    async fn sensor_provider_errors_are_exposed_by_snapshot_api() {
        let state = test_state();
        state.extra.write().unwrap().provider_error = Some("PowerShell parser failed".into());
        let response = build_router(state)
            .oneshot(
                Request::builder()
                    .uri("/api/v1/snapshot")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let json: serde_json::Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(json["sensor_provider_error"], "PowerShell parser failed");
    }

    #[tokio::test]
    async fn local_frontend_and_api_contract_are_served() {
        let router = build_router(test_state());

        let html = router
            .clone()
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(html.status(), StatusCode::OK);
        assert!(html.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .contains("text/html"));

        let session = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/session")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(session.status(), StatusCode::OK);
        assert!(session.headers().contains_key(header::SET_COOKIE));
        let session: serde_json::Value =
            serde_json::from_slice(&to_bytes(session.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert!(session["csrf_token"]
            .as_str()
            .is_some_and(|v| !v.is_empty()));

        for (path, required_field) in [
            ("/api/v1/status", "metric_options"),
            ("/api/v1/settings", "revision"),
            ("/api/v1/snapshot", "timestamp_ms"),
        ] {
            let response = router
                .clone()
                .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            let json: serde_json::Value =
                serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                    .unwrap();
            assert!(!json[required_field].is_null(), "{path}: {required_field}");
        }
    }
}
