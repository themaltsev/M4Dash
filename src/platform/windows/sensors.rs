//! Windows hardware sensor collection.
//!
//! Uses NVML for GPU, WMI for CPU/RAM, registry for motherboard info.

use crate::core::sensors::{Snapshot, ExtraSnapshot, DiskMetric, NetworkMetric};
use std::sync::{Arc, RwLock};
use std::time::Duration;

/// Collect hardware snapshot on Windows.
pub fn collect_snapshot(
    snapshot: &mut Snapshot,
    extra: &mut ExtraSnapshot,
    shutdown: &std::sync::atomic::AtomicBool,
) {
    use sysinfo::{Disks, Networks, System};

    let mut sys = System::new_all();
    let mut disks = Disks::new_with_refreshed_list();
    let mut networks = Networks::new_with_refreshed_list();

    // CPU
    sys.refresh_cpu_usage();
    snapshot.cpu_usage = sys.global_cpu_usage();
    snapshot.cpu_name = sys.cpus().first().map(|c| c.brand().to_string()).unwrap_or_default();
    snapshot.cpu_frequency_mhz = sys.global_cpu_frequency().0;
    snapshot.cpu_threads = sys.cpus().len();

    // RAM
    snapshot.ram_used_bytes = sys.used_memory();
    snapshot.ram_total_bytes = sys.total_memory();

    // GPU (NVML)
    if let Ok(nvml) = nvml_wrapper::Nvml::init() {
        if let Ok(device) = nvml.device_by_index(0) {
            snapshot.gpu_name = device.name().ok();
            snapshot.gpu_utilization_pct = device.utilization_rates().ok().map(|u| u.gpu as u32);
            snapshot.gpu_temp_c = device.temperature(nvml_wrapper::device::Temperature::GPU).ok().map(|t| t as u32);
            if let Ok(mem) = device.memory_info() {
                snapshot.vram_used_mib = Some((mem.used / 1_048_576) as u32);
                snapshot.vram_total_mib = Some((mem.total / 1_048_576) as u32);
            }
        }
    }

    // Disks
    disks.refresh();
    snapshot.disks = disks
        .iter()
        .filter(|d| d.kind() == sysinfo::DiskType::SSD || d.kind() == sysinfo::DiskType::HDD)
        .map(|d| DiskMetric {
            id: d.name().to_string_lossy().to_string(),
            name: d.mount_point().to_string_lossy().to_string(),
            kind: format!("{:?}", d.kind()),
            total_bytes: d.total_space(),
            read_bytes_per_sec: d.read_bytes(),
            written_bytes_per_sec: d.write_bytes(),
        })
        .collect();

    // Networks
    networks.refresh();
    snapshot.networks = networks
        .iter()
        .filter(|n| !n.name().is_empty())
        .map(|n| NetworkMetric {
            name: n.name().to_string(),
            received_bytes_per_sec: n.received(),
            sent_bytes_per_sec: n.transmitted(),
        })
        .collect();

    snapshot.sampled_unix_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);

    // Extra sensors (WMI)
    collect_extra(extra);
}

fn collect_extra(extra: &mut ExtraSnapshot) {
    // TODO: WMI queries for motherboard, memory type, etc.
    // This is a stub — will be implemented with windows crate WMI queries
    extra.cpu_temperature_c = None;
    extra.motherboard_name = String::new();
}

/// Start the hardware polling loop.
pub fn start(
    out: Arc<RwLock<Snapshot>>,
    extra: Arc<RwLock<ExtraSnapshot>>,
    settings: crate::config::Settings,
    shutdown: Arc<std::sync::atomic::AtomicBool>,
) {
    let interval = Duration::from_millis(settings.refresh_ms as u64);
    let mut last_sample = std::time::Instant::now();

    std::thread::Builder::new()
        .name("m4-hardware-monitor".into())
        .spawn(move || {
            loop {
                if shutdown.load(std::sync::atomic::Ordering::SeqCst) {
                    break;
                }

                let now = std::time::Instant::now();
                if now.duration_since(last_sample) >= interval {
                    last_sample = now;

                    let mut snapshot = Snapshot::default();
                    let mut extra_snapshot = ExtraSnapshot::default();
                    collect_snapshot(&mut snapshot, &mut extra_snapshot, &shutdown);

                    if let Ok(mut out) = out.try_write() {
                        *out = snapshot;
                    }
                    if let Ok(mut ex) = extra.try_write() {
                        *ex = extra_snapshot;
                    }
                }

                std::thread::sleep(Duration::from_millis(100));
            }
        })
        .ok();
}
