//! Platform-independent sensor data structures and polling.
//!
//! This module provides:
//! - `Snapshot` / `ExtraSnapshot` / `DiskMetric` / `NetworkMetric` types
//! - `start()` polling loop (platform-specific adapter calls)
//! - `Capabilities` struct for API reporting

use serde::{Deserialize, Serialize};
use std::sync::{Arc, RwLock};

// Re-export types from original hardware.rs
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Snapshot {
    pub cpu_name: String,
    pub cpu_usage: f32,
    pub cpu_frequency_mhz: u64,
    pub cpu_threads: usize,
    pub cpu_temperature_c: Option<f32>,
    pub ram_used_bytes: u64,
    pub ram_total_bytes: u64,
    pub gpu_name: Option<String>,
    pub gpu_utilization_pct: Option<u32>,
    pub gpu_temp_c: Option<u32>,
    pub vram_used_mib: Option<u32>,
    pub vram_total_mib: Option<u32>,
    pub disks: Vec<DiskMetric>,
    pub networks: Vec<NetworkMetric>,
    pub sampled_unix_ms: u128,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtraSnapshot {
    pub cpu_temperature_c: Option<f32>,
    pub cpu_temperature_sensor: Option<String>,
    pub memory_type: Option<String>,
    pub memory_speed_mhz: Option<u32>,
    pub motherboard_name: Option<String>,
    pub motherboard_sensors: Vec<BoardSensor>,
    pub provider_error: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardSensor {
    pub name: String,
    pub kind: String,
    pub value: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DiskMetric {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub total_bytes: u64,
    pub read_bytes_per_sec: u64,
    pub written_bytes_per_sec: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NetworkMetric {
    pub name: String,
    pub received_bytes_per_sec: u64,
    pub sent_bytes_per_sec: u64,
}

/// Capabilities reported by the API — which sensors/features are available.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Capabilities {
    pub has_cpu: bool,
    pub has_gpu: bool,
    pub has_ram: bool,
    pub has_disks: bool,
    pub has_network: bool,
    pub has_motherboard: bool,
    pub has_fans: bool,
    pub has_temperature: bool,
    pub has_vram: bool,
    pub has_llm: bool,
    pub has_lm_studio: bool,
    pub has_rusting_strata: bool,
}

/// Start the sensor polling loop. Platform-specific adapter provides the actual data.
pub fn start(
    out: Arc<RwLock<Snapshot>>,
    extra: Arc<RwLock<ExtraSnapshot>>,
    settings: crate::config::Settings,
    shutdown: Arc<std::sync::atomic::AtomicBool>,
    event_tx: Option<crate::web::api::EventChannel>,
) {
    // TODO: Platform adapter will be injected here.
    // For now, delegate to the existing hardware::start implementation.
    crate::hardware::start(out, extra, settings, shutdown, event_tx);
}
