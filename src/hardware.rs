use crate::config::Settings;
use serde::{Deserialize, Serialize};
use std::{
    io::{BufRead, BufReader},
    process::{Command, Stdio},
    sync::{Arc, RwLock},
    thread,
    time::Duration,
};
use sysinfo::{Disks, Networks, System};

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
    pub cpu_frequency_mhz: Option<f32>,
    pub memory_type: Option<String>,
    #[serde(default)]
    pub memory_modules: Vec<String>,
    #[serde(default)]
    pub network_disks: Vec<NetworkDisk>,
    pub memory_speed_mhz: Option<u32>,
    pub motherboard_name: Option<String>,
    pub motherboard_sensors: Vec<BoardSensor>,
    pub provider_error: Option<String>,
}
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkDisk {
    pub id: String,
    pub name: String,
    pub path: String,
    pub total_bytes: Option<f64>,
    pub used_bytes: Option<f64>,
}
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardSensor {
    pub name: String,
    pub kind: String,
    pub value: f32,
}

pub(crate) fn parse_lhm_sample(line: &str) -> Result<ExtraSnapshot, serde_json::Error> {
    serde_json::from_str(line)
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DiskMetric {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub total_bytes: u64,
    #[serde(default)]
    pub used_bytes: Option<u64>,
    pub read_bytes_per_sec: u64,
    pub written_bytes_per_sec: u64,
}
impl DiskMetric {
    pub fn usage_pct(&self) -> Option<f64> {
        let used = self.used_bytes?;
        (self.total_bytes > 0 && used <= self.total_bytes)
            .then(|| used as f64 * 100.0 / self.total_bytes as f64)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NetworkMetric {
    pub name: String,
    pub received_bytes_per_sec: u64,
    pub sent_bytes_per_sec: u64,
}

pub fn start(
    out: Arc<RwLock<Snapshot>>,
    extra: Arc<RwLock<ExtraSnapshot>>,
    settings: Arc<RwLock<Settings>>,
    shutdown: Arc<std::sync::atomic::AtomicBool>,
    event_tx: Option<crate::web::api::EventChannel>,
) {
    start_lhm_provider(extra.clone(), shutdown.clone());
    thread::Builder::new()
        .name("m4-hardware-monitor".into())
        .spawn(move || {
            let mut sys = System::new_all();
            let mut disks = Disks::new_with_refreshed_list();
            let mut networks = Networks::new_with_refreshed_list();
            let mut nvml = nvml_wrapper::Nvml::init().ok();
            let mut last_sample = std::time::Instant::now();
            loop {
                sys.refresh_cpu_usage();
                sys.refresh_memory();
                disks.refresh(true);
                networks.refresh(true);
                let elapsed_secs = last_sample.elapsed().as_secs_f64().max(0.001);
                last_sample = std::time::Instant::now();
                let cpu_name = sys
                    .cpus()
                    .first()
                    .map(|c| c.brand().to_string())
                    .unwrap_or_else(|| "CPU".into());
                let cpu_usage = sys.global_cpu_usage();
                let cpu_frequency_mhz = sys.cpus().first().map(|c| c.frequency()).unwrap_or(0);
                let cpu_threads = sys.cpus().len();
                // sysinfo/WMI ACPI readings cannot be identified as CPU package/Tctl, so never label them as CPU temperature.
                let cpu_temperature_c: Option<f32> = None;
                let gpu = nvml
                    .as_mut()
                    .and_then(|n| n.device_by_index(0).ok())
                    .map(|d| {
                        let name = d.name().unwrap_or_else(|_| "NVIDIA GPU".into());
                        let util = d.utilization_rates().ok().map(|u| u.gpu);
                        let temp = d
                            .temperature(
                                nvml_wrapper::enum_wrappers::device::TemperatureSensor::Gpu,
                            )
                            .ok();
                        let mem = d.memory_info().ok();
                        (
                            name,
                            util,
                            temp,
                            mem.as_ref().map(|m| (m.used / 1048576) as u32),
                            mem.map(|m| (m.total / 1048576) as u32),
                        )
                    });
                if nvml.is_some() && gpu.is_none() {
                    nvml = None;
                }
                let snapshot = Snapshot {
                    cpu_name,
                    cpu_usage,
                    cpu_frequency_mhz,
                    cpu_threads,
                    cpu_temperature_c,
                    ram_used_bytes: sys.used_memory(),
                    ram_total_bytes: sys.total_memory(),
                    gpu_name: gpu.as_ref().map(|g| g.0.clone()),
                    gpu_utilization_pct: gpu.as_ref().and_then(|g| g.1),
                    gpu_temp_c: gpu.as_ref().and_then(|g| g.2),
                    vram_used_mib: gpu.as_ref().and_then(|g| g.3),
                    vram_total_mib: gpu.as_ref().and_then(|g| g.4),
                    disks: disks
                        .iter()
                        .map(|d| {
                            let usage = d.usage();
                            let total = d.total_space();
                            let available = d.available_space();
                            DiskMetric {
                                id: format!(
                                    "{}|{}",
                                    d.mount_point().to_string_lossy(),
                                    d.name().to_string_lossy()
                                ),
                                name: d.name().to_string_lossy().into_owned(),
                                kind: format!("{:?}", d.kind()),
                                total_bytes: total,
                                used_bytes: (total > 0).then(|| total.checked_sub(available)).flatten(),
                                read_bytes_per_sec: (usage.read_bytes as f64 / elapsed_secs) as u64,
                                written_bytes_per_sec: (usage.written_bytes as f64 / elapsed_secs)
                                    as u64,
                            }
                        })
                        .collect(),
                    networks: networks
                        .iter()
                        .map(|(name, n)| NetworkMetric {
                            name: name.clone(),
                            received_bytes_per_sec: (n.received() as f64 / elapsed_secs) as u64,
                            sent_bytes_per_sec: (n.transmitted() as f64 / elapsed_secs) as u64,
                        })
                        .collect(),
                    sampled_unix_ms: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis(),
                };
                if let Ok(mut target) = out.write() {
                    *target = snapshot;
                }
                // Broadcast SSE event to web frontend
                if let Some(ref tx) = event_tx {
                    let _ = tx.send(crate::web::api::ApiEvent::Sensors);
                }
                let refresh_ms = settings
                    .read()
                    .map(|settings| settings.refresh_ms)
                    .unwrap_or(500)
                    .clamp(100, 10_000);
                thread::sleep(Duration::from_millis(refresh_ms));
            }
        })
        .expect("spawn hardware collector");
}

#[cfg(not(windows))]
fn start_lhm_provider(
    _out: Arc<RwLock<ExtraSnapshot>>,
    _shutdown: Arc<std::sync::atomic::AtomicBool>,
) {
    // LibreHardwareMonitor sidecar exists only on Windows; other platforms
    // simply never receive board sensor samples.
}

#[cfg(windows)]
fn start_lhm_provider(
    out: Arc<RwLock<ExtraSnapshot>>,
    shutdown: Arc<std::sync::atomic::AtomicBool>,
) {
    thread::Builder::new()
        .name("m4-lhm-hardware-provider".into())
        .spawn(move || {
            use std::os::windows::process::CommandExt;
            use std::sync::atomic::Ordering;

            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let Some(dir) = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(ToOwned::to_owned))
            else {
                let message = "Unable to locate the M4Dash executable directory for LHM".to_owned();
                tracing::error!("{}", message);
                if let Ok(mut sample) = out.write() {
                    sample.provider_error = Some(message);
                }
                return;
            };
            let script = dir.join("hardware-sensors.ps1");
            let library = dir.join("LibreHardwareMonitorLib.dll");
            if !script.is_file() || !library.is_file() {
                let message = format!(
                    "LHM sensor provider files are missing (script={}, library={})",
                    script.is_file(),
                    library.is_file()
                );
                tracing::error!("{}", message);
                if let Ok(mut sample) = out.write() {
                    sample.provider_error = Some(message);
                }
                return;
            }

            tracing::info!("Starting LHM sensor provider");
            let mut child = match Command::new("powershell.exe")
                .args([
                    "-NoLogo",
                    "-NoProfile",
                    "-NonInteractive",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-File",
                ])
                .arg(&script)
                .arg("-LhmPath")
                .arg(&library)
                .creation_flags(CREATE_NO_WINDOW)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
            {
                Ok(child) => child,
                Err(error) => {
                    let message = format!("Unable to start LHM PowerShell provider: {error}");
                    tracing::error!("{}", message);
                    if let Ok(mut sample) = out.write() {
                        sample.provider_error = Some(message);
                    }
                    return;
                }
            };

            let stderr_reader = child.stderr.take().map(|mut stderr| {
                thread::spawn(move || {
                    use std::io::Read;

                    // Drain stderr to avoid blocking PowerShell, but keep the diagnostic bounded.
                    let mut captured = Vec::with_capacity(4096);
                    let mut buffer = [0u8; 1024];
                    loop {
                        match stderr.read(&mut buffer) {
                            Ok(0) | Err(_) => break,
                            Ok(read) => {
                                let remaining = 4096usize.saturating_sub(captured.len());
                                captured.extend_from_slice(&buffer[..read.min(remaining)]);
                            }
                        }
                    }
                    String::from_utf8_lossy(&captured).into_owned()
                })
            });

            let mut stream_error = None;
            let mut line_number = 0usize;
            if let Some(stdout) = child.stdout.take() {
                let reader = BufReader::new(stdout);
                for line in reader.lines() {
                    if shutdown.load(Ordering::Acquire) {
                        break;
                    }
                    match line {
                        Ok(line) if !line.trim().is_empty() => {
                            line_number += 1;
                            match parse_lhm_sample(&line) {
                                Ok(sample) => {
                                    if let Ok(mut target) = out.write() {
                                        *target = sample;
                                    }
                                }
                                Err(error) => {
                                    let message = format!(
                                        "Invalid LHM JSON sample at line {line_number} ({} bytes): {error}",
                                        line.len()
                                    );
                                    tracing::warn!("{}", message);
                                    if let Ok(mut sample) = out.write() {
                                        sample.provider_error = Some(message);
                                    }
                                }
                            }
                        }
                        Ok(_) => {}
                        Err(error) => {
                            let message = format!("LHM sensor provider stream failed: {error}");
                            tracing::warn!("{}", message);
                            stream_error = Some(message);
                            break;
                        }
                    }
                }
            } else {
                stream_error = Some("LHM sensor provider stdout is unavailable".to_owned());
            }

            let _ = child.kill();
            let status = child
                .wait()
                .map(|status| status.to_string())
                .unwrap_or_else(|error| format!("unknown status ({error})"));
            let stderr = stderr_reader
                .and_then(|reader| reader.join().ok())
                .unwrap_or_default();
            if !shutdown.load(Ordering::Acquire) {
                let stderr = stderr.split_whitespace().collect::<Vec<_>>().join(" ");
                let stderr: String = stderr.chars().take(1200).collect();
                let message = if let Some(error) = stream_error {
                    error
                } else if stderr.is_empty() {
                    format!("LHM PowerShell provider exited unexpectedly ({status})")
                } else {
                    format!("LHM PowerShell provider exited ({status}): {stderr}")
                };
                tracing::error!("{}", message);
                if let Ok(mut sample) = out.write() {
                    sample.provider_error = Some(message);
                }
            }
        })
        .expect("spawn LHM hardware provider");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lhm_sample_uses_the_power_shell_camel_case_contract() {
        let line = r#"{"cpuTemperatureC":52.75,"cpuTemperatureSensor":"Core (Tctl/Tdie)","cpuFrequencyMhz":4177.0,"networkDisks":[],"memoryModules":["test-module"],"memoryType":"DDR4","memorySpeedMhz":3600,"cpuName":"Test CPU","motherboardName":"Test board","motherboardSensors":[{"name":"System 1","kind":"Temperature","value":31.5},{"name":"CPU Fan","kind":"Fan","value":875.0}],"providerError":null}"#;
        let sample = parse_lhm_sample(line).expect("PowerShell sample should deserialize");
        assert_eq!(sample.cpu_temperature_c, Some(52.75));
        assert_eq!(sample.cpu_temperature_sensor.as_deref(), Some("Core (Tctl/Tdie)"));
        assert_eq!(sample.motherboard_name.as_deref(), Some("Test board"));
        assert_eq!(sample.motherboard_sensors.len(), 2);
        assert_eq!(sample.motherboard_sensors[1].kind, "Fan");
        assert_eq!(sample.motherboard_sensors[1].value, 875.0);
        assert!(sample.provider_error.is_none());
    }

    #[test]
    fn lhm_power_shell_script_has_utf8_bom_for_windows_powershell_51() {
        const UTF8_BOM: &[u8] = &[0xEF, 0xBB, 0xBF];
        assert!(
            include_bytes!("../assets/hardware-sensors.ps1").starts_with(UTF8_BOM),
            "Windows PowerShell 5.1 needs the UTF-8 BOM to parse non-ASCII script text"
        );
    }
}
