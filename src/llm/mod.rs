mod parser;
use crate::config::{LlmProvider, Settings};
pub use parser::{LlmParser, LlmPhase};
use serde::{Deserialize, Serialize};
#[cfg(windows)]
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::PathBuf,
};
use std::{
    sync::{Arc, RwLock},
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::Command,
    time,
};

#[cfg(windows)]
// Keep the background console-only LM Studio CLI from flashing a terminal window.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LlmSnapshot {
    pub server_available: bool,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub phase: LlmPhase,
    pub progress_pct: Option<f32>,
    pub speed_tps: Option<f32>,
    pub final_speed_tps: Option<f32>,
    pub prefill_tps: Option<f32>,
    pub decode_tps: Option<f32>,
    pub total_tokens: Option<u64>,
    pub cached_tokens: Option<u64>,
    pub ctx_used: Option<u64>,
    pub ctx_total: Option<u64>,
    pub vram_used: Option<u64>,
    pub vram_total: Option<u64>,
    pub uptime_s: Option<u64>,
    pub device: Option<String>,
    pub tokens_prompt: Option<u64>,
    pub tokens_decoded: Option<u64>,
    pub requests: Vec<LlmRequest>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LlmRequest {
    pub id: String,
    pub timestamp_ms: u64,
    pub prompt_tokens: Option<u64>,
    pub cached_tokens: Option<u64>,
    pub completion_tokens: Option<u64>,
    pub prefill_tps: Option<f32>,
    pub decode_tps: Option<f32>,
}

pub fn start(
    out: Arc<RwLock<LlmSnapshot>>,
    settings: Arc<RwLock<Settings>>,
    event_tx: Option<crate::web::api::EventChannel>,
) {
    std::thread::Builder::new().name("m4-llm-provider".into()).spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("tokio runtime");
        rt.block_on(async move {
            let mut parser = LlmParser::default();
            // These endpoints are local services; never route loopback traffic through a
            // desktop HTTP proxy inherited from the environment.
            let api = reqwest::Client::builder()
                .no_proxy()
                .timeout(Duration::from_secs(2))
                .build()
                .unwrap();
            let lm_snapshot = Arc::new(RwLock::new(LlmSnapshot::default()));
            let strata_snapshot: Arc<RwLock<Option<(Instant, LlmSnapshot)>>> = Arc::new(RwLock::new(None));
            let poll_api = api.clone();
            let poll_lm = lm_snapshot.clone();
            let poll_strata = strata_snapshot.clone();
            let poll_out = out.clone();
            let poll_settings = settings.clone();
            let poll_event_tx = event_tx.clone();
            tokio::spawn(async move {
                let mut tick = time::interval(Duration::from_secs(1));
                let mut previous = PreviousTokenCounters::default();
                let mut request_history = RequestHistory::default();
                loop {
                    tick.tick().await;
                    let now = Instant::now();
                    let current = read_settings(&poll_settings);
                    let snapshot = if matches!(current.llm_provider, LlmProvider::LlamaCpp | LlmProvider::Ollama) {
                        poll_external(&poll_api, current.llm_provider, &current).await
                    } else if current.llm_provider != LlmProvider::LmStudio {
                        let base = current.strata_api.trim_end_matches('/');
                        match poll_api.get(format!("{base}/api/stats")).send().await {
                            Ok(r) if r.status().is_success() => r.json::<RustingStrataStats>().await.ok()
                                .map(|mut stats| {
                                    stats.live_prefill_tps = read_live_prefill_rate();
                                    strata_snapshot_from_stats(stats, &mut previous, now, &mut request_history)
                                }),
                            // Older RustingStrata builds expose the OpenAI-compatible model
                            // inventory but not /api/stats. Still show the loaded model name;
                            // live TPS is only available from /api/stats.
                            _ => match poll_api.get(format!("{base}/v1/models")).send().await {
                                Ok(r) if r.status().is_success() => r
                                    .json::<serde_json::Value>()
                                    .await
                                    .ok()
                                    .and_then(strata_snapshot_from_models),
                                _ => None,
                            },
                        }
                    } else {
                        previous = PreviousTokenCounters::default();
                        None
                    };
                    if let Ok(mut state) = poll_strata.write() {
                        *state = snapshot.map(|s| (now, s));
                    }
                    publish_selected(&poll_out, &poll_lm, &poll_strata, &poll_settings, None);
                }
            });
            let mut inventory_tick = time::interval(Duration::from_secs(3));
            let mut mode_tick = time::interval(Duration::from_secs(1));
            loop {
                let current = read_settings(&settings);
                if !matches!(current.llm_provider, LlmProvider::Automatic | LlmProvider::LmStudio) {
                    time::sleep(Duration::from_secs(1)).await;
                    continue;
                }
                let cli = find_lms(&current.lms_path);
                if let Some(cli) = cli {
                    let mut command = Command::new(cli);
                    command
                        .args(["log", "stream", "--source", "runtime"])
                        .stdout(std::process::Stdio::piped())
                        .stderr(std::process::Stdio::null())
                        // The collector owns this long-running CLI process; never orphan it when
                        // the app closes or its runtime is shut down.
                        .kill_on_drop(true);
                    #[cfg(windows)]
                    command.creation_flags(CREATE_NO_WINDOW);
                    let mut child = match command.spawn() {
                        Ok(p) => p, Err(e) => { tracing::warn!("Unable to start lms runtime stream: {e}"); time::sleep(Duration::from_secs(4)).await; continue; }
                    };
                    if let Some(stdout) = child.stdout.take() {
                        let mut lines = BufReader::new(stdout).lines();
                        loop {
                            tokio::select! {
                                line = lines.next_line() => match line {
                                    Ok(Some(line)) => { parser.process(&line); if let Ok(mut s)=lm_snapshot.write(){*s=parser.snapshot();} publish_selected(&out, &lm_snapshot, &strata_snapshot, &settings, poll_event_tx.as_ref()); }
                                    _ => break,
                                },
                                _ = inventory_tick.tick() => {
                                    if !matches!(read_settings(&settings).llm_provider, LlmProvider::Automatic | LlmProvider::LmStudio) { break; }
                                    let base = read_settings(&settings).llm_api.trim_end_matches('/').to_owned();
                                    let response = api.get(format!("{base}/api/v1/models")).send().await;
                                    let inventory = match response { Ok(r) if r.status().is_success()=>r.json::<serde_json::Value>().await.ok(), _=>None };
                                    let loaded = inventory.is_some();
                                    let models = inventory.as_ref().map(read_loaded_models).unwrap_or_default();
                                    parser.set_inventory(loaded,models);
                                    if let Ok(mut s)=lm_snapshot.write(){*s=parser.snapshot();}
                                    publish_selected(&out, &lm_snapshot, &strata_snapshot, &settings, poll_event_tx.as_ref());
                                },
                                _ = mode_tick.tick() => {
                                    if !matches!(read_settings(&settings).llm_provider, LlmProvider::Automatic | LlmProvider::LmStudio) { break; }
                                },
                            }
                        }
                    }
                    let _ = child.kill().await;
                } else {
                    tokio::select! {
                        _ = inventory_tick.tick() => {
                            if !matches!(read_settings(&settings).llm_provider, LlmProvider::Automatic | LlmProvider::LmStudio) { continue; }
                            let base = read_settings(&settings).llm_api.trim_end_matches('/').to_owned();
                            let response = api.get(format!("{base}/api/v1/models")).send().await;
                            let inventory = match response { Ok(r) if r.status().is_success()=>r.json::<serde_json::Value>().await.ok(), _=>None };
                            let loaded = inventory.is_some();
                            let models = inventory.as_ref().map(read_loaded_models).unwrap_or_default();
                            parser.set_inventory(loaded, models);
                            if let Ok(mut s)=lm_snapshot.write(){*s=parser.snapshot();}
                            publish_selected(&out, &lm_snapshot, &strata_snapshot, &settings, poll_event_tx.as_ref());
                        },
                        _ = time::sleep(Duration::from_secs(1)) => {}
                    }
                }
            }
        });
    }).expect("spawn llm collector");
}


fn ollama_snapshot(root: serde_json::Value) -> Option<LlmSnapshot> {
    let models = root.get("models")?.as_array()?;
    let first = models.first();
    let model = first.and_then(|m| m.get("name").or_else(|| m.get("model")))
        .and_then(|v| v.as_str()).map(str::to_owned);
    let vram_used = first.and_then(|m| m.get("size_vram")).and_then(|v| v.as_u64());
    let ctx_total = first.and_then(|m| m.get("context_length")).and_then(|v| v.as_u64());
    Some(LlmSnapshot {
        server_available: true, model: model.clone(),
        phase: if model.is_some() { LlmPhase::Idle } else { LlmPhase::NoModel },
        vram_used, ctx_total, ..Default::default()
    })
}

fn llama_cpp_snapshot(models: serde_json::Value, slots: Option<serde_json::Value>) -> Option<LlmSnapshot> {
    let entries = models.get("data")?.as_array()?;
    let model = entries.iter().find_map(|m| m.get("id").and_then(|v| v.as_str()))
        .map(str::to_owned);
    let slots = slots.as_ref().and_then(|v| v.as_array());
    let active = slots.map(|rows| rows.iter().any(|slot|
        slot.get("is_processing").and_then(|v| v.as_bool()).unwrap_or(false)
    )).unwrap_or(false);
    let ctx_used = slots.and_then(|rows| rows.iter().filter_map(|slot|
        slot.get("n_past").and_then(|v| v.as_u64())
    ).max());
    let ctx_total = slots.and_then(|rows| rows.iter().filter_map(|slot|
        slot.get("n_ctx").and_then(|v| v.as_u64())
    ).max());
    Some(LlmSnapshot {
        server_available: true, model: model.clone(),
        phase: if model.is_none() { LlmPhase::NoModel }
            else if active { LlmPhase::Preparing } else { LlmPhase::Idle },
        ctx_used, ctx_total, ..Default::default()
    })
}

// Optional llama.cpp Prometheus metrics (--metrics). Only report measured
// values; counters alone do not prove the current request phase or live TPS.
fn llama_cpp_metrics(snapshot: &mut LlmSnapshot, metrics: &str) {
    fn metric(text: &str, names: &[&str]) -> Option<f64> {
        text.lines().filter(|line| !line.starts_with('#')).find_map(|line| {
            let (name, value) = line.split_once(char::is_whitespace)?;
            if !names.iter().any(|wanted| name == *wanted) { return None; }
            value.trim().split_whitespace().next()?.parse::<f64>().ok()
                .filter(|v| v.is_finite() && *v >= 0.0)
        })
    }
    let processing = metric(metrics, &["llamacpp:requests_processing", "llamacpp_requests_processing"]);
    let deferred = metric(metrics, &["llamacpp:requests_deferred", "llamacpp_requests_deferred"]);
    if snapshot.model.is_some() && processing.unwrap_or(0.0) > 0.0 {
        snapshot.phase = LlmPhase::Preparing;
    }
    // Do not infer Prefill/Decode from queue size: both require phase-specific evidence.
    if snapshot.model.is_some() && deferred.unwrap_or(0.0) > 0.0
        && snapshot.phase == LlmPhase::Idle {
        snapshot.phase = LlmPhase::Preparing;
    }
    if let Some(tokens) = metric(metrics, &["llamacpp:kv_cache_usage_ratio", "llamacpp_kv_cache_usage_ratio"]) {
        if let Some(total) = snapshot.ctx_total {
            snapshot.ctx_used = Some((tokens.min(1.0) * total as f64).round() as u64);
        }
    }
}

async fn poll_external(api: &reqwest::Client, provider: LlmProvider, settings: &Settings) -> Option<LlmSnapshot> {
    match provider {
        LlmProvider::Ollama => {
            let base = settings.ollama_api.trim_end_matches('/');
            let response = api.get(format!("{base}/api/ps")).send().await.ok()?;
            if !response.status().is_success() { return None; }
            ollama_snapshot(response.json().await.ok()?)
        }
        LlmProvider::LlamaCpp => {
            let base = settings.llama_cpp_api.trim_end_matches('/');
            let response = api.get(format!("{base}/v1/models")).send().await.ok()?;
            if !response.status().is_success() { return None; }
            let models = response.json().await.ok()?;
            let slots = match api.get(format!("{base}/slots")).send().await {
                Ok(r) if r.status().is_success() => r.json().await.ok(),
                _ => None,
            };
            let mut snapshot = llama_cpp_snapshot(models, slots)?;
            // Metrics are optional and disabled on many default llama.cpp builds.
            if let Ok(response) = api.get(format!("{base}/metrics")).send().await {
                if response.status().is_success() {
                    if let Ok(body) = response.text().await {
                        llama_cpp_metrics(&mut snapshot, &body);
                    }
                }
            }
            Some(snapshot)
        }
        _ => None,
    }
}

fn strata_snapshot_from_models(root: serde_json::Value) -> Option<LlmSnapshot> {
    let models = root.get("data")?.as_array()?;
    let model = models
        .iter()
        .filter_map(|entry| entry.get("id").and_then(serde_json::Value::as_str))
        .map(str::trim)
        .find(|id| !id.is_empty())
        .map(str::to_owned);
    Some(LlmSnapshot {
        server_available: true,
        phase: if model.is_some() {
            LlmPhase::Idle
        } else {
            LlmPhase::NoModel
        },
        model,
        ..Default::default()
    })
}

fn read_settings(settings: &Arc<RwLock<Settings>>) -> Settings {
    settings.read().map(|s| s.clone()).unwrap_or_default()
}

#[derive(Deserialize)]
struct RustingStrataStats {
    model: Option<String>,
    #[serde(default)]
    busy: usize,
    #[serde(default)]
    live_tokens: usize,
    #[serde(skip)]
    live_prefill_tps: Option<f32>,
    #[serde(default)]
    cached_tokens: usize,
    #[serde(default)]
    prompt_tokens: usize,
    #[serde(default)]
    completion_tokens: usize,
    #[serde(default)]
    ctx: usize,
    /// Context window capacity (tokens). Returns 0 if not available.
    #[serde(default)]
    ctx_total: usize,
    #[serde(default)]
    vram: Vec<u64>,
    #[serde(default)]
    uptime_s: u64,
    #[serde(default)]
    device: String,
    #[serde(default)]
    backend: String,
    #[serde(default)]
    recent: Vec<RustingStrataRequest>,
}

#[derive(Deserialize)]
struct RustingStrataRequest {
    model: String,
    completion_tokens: usize,
    decode_ms: f64,
    prefill_ms: f64,
    prompt_tokens: usize,
    cached_tokens: usize,
}

#[derive(Default)]
struct RequestHistory {
    recent_signatures: Vec<String>,
    rows: Vec<LlmRequest>,
}

#[derive(Default)]
struct PreviousTokenCounters {
    generated: Option<(usize, Instant)>,
}

fn sample_token_rate(
    previous: &mut Option<(usize, Instant)>,
    current: usize,
    now: Instant,
) -> Option<f32> {
    let rate = previous
        .and_then(|(tokens, at)| {
            let elapsed = now.duration_since(at).as_secs_f32();
            (current > tokens && elapsed > 0.0).then_some((current - tokens) as f32 / elapsed)
        })
        .filter(|value| value.is_finite() && *value > 0.0 && *value < 100_000.0);
    *previous = Some((current, now));
    rate
}

#[cfg(windows)]
fn read_live_prefill_rate() -> Option<f32> {
    let mut path = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    path.push("M4Dash");
    path.push("strata-prefill.log");
    let metadata = std::fs::metadata(&path).ok()?;
    if metadata.modified().ok()?.elapsed().ok()? > Duration::from_secs(5) {
        return None;
    }
    let mut file = File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    const TAIL_BYTES: u64 = 8192;
    file.seek(SeekFrom::Start(len.saturating_sub(TAIL_BYTES)))
        .ok()?;
    let mut tail = Vec::new();
    file.take(TAIL_BYTES).read_to_end(&mut tail).ok()?;
    String::from_utf8_lossy(&tail)
        .lines()
        .rev()
        .find_map(parse_prefill_rate_line)
}

#[cfg(not(windows))]
fn read_live_prefill_rate() -> Option<f32> {
    None
}

fn parse_prefill_rate_line(line: &str) -> Option<f32> {
    let (_, telemetry) = line.split_once("prefill:")?;
    let mut fields = telemetry.split_whitespace();
    let rate = fields.next()?.parse::<f32>().ok()?;
    (fields.next()?.trim_end_matches(',') == "tok/s"
        && rate.is_finite()
        && rate > 0.0
        && rate < 100_000.0)
        .then_some(rate)
}

impl RequestHistory {
    fn update(&mut self, recent: &[RustingStrataRequest], now_ms: u64) {
        let signatures = recent.iter().map(request_signature).collect::<Vec<_>>();
        let overlap = (1..=self.recent_signatures.len().min(signatures.len()))
            .rev()
            .find(|count| {
                self.recent_signatures[self.recent_signatures.len() - count..]
                    == signatures[..*count]
            })
            .unwrap_or(0);
        for (index, request) in recent.iter().enumerate().skip(overlap) {
            let prefill_tps = (request.prefill_ms > 0.0)
                .then_some(
                    request.prompt_tokens.saturating_sub(request.cached_tokens) as f32 * 1000.0
                        / request.prefill_ms as f32,
                )
                .filter(|value| value.is_finite() && *value > 0.0);
            let decode_tps = (request.decode_ms > 0.0)
                .then_some(request.completion_tokens as f32 * 1000.0 / request.decode_ms as f32)
                .filter(|value| value.is_finite() && *value > 0.0);
            let signature = &signatures[index];
            self.rows.push(LlmRequest {
                id: format!("{now_ms}-{index}-{signature}"),
                timestamp_ms: now_ms,
                prompt_tokens: Some(request.prompt_tokens as u64),
                cached_tokens: Some(request.cached_tokens as u64),
                completion_tokens: Some(request.completion_tokens as u64),
                prefill_tps,
                decode_tps,
            });
        }
        self.recent_signatures = signatures;
        if self.rows.len() > 30 {
            self.rows.drain(..self.rows.len() - 30);
        }
    }
}

fn request_signature(request: &RustingStrataRequest) -> String {
    format!(
        "{}:{}:{}:{}:{}:{}",
        request.model,
        request.prompt_tokens,
        request.cached_tokens,
        request.completion_tokens,
        request.prefill_ms.to_bits(),
        request.decode_ms.to_bits(),
    )
}

fn strata_snapshot_from_stats(
    stats: RustingStrataStats,
    previous: &mut PreviousTokenCounters,
    now: Instant,
    request_history: &mut RequestHistory,
) -> LlmSnapshot {
    let timestamp_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or_default();
    request_history.update(&stats.recent, timestamp_ms);
    let model = stats.model.filter(|m| !m.trim().is_empty());
    let model_loaded = model.is_some();
    let final_speed_tps = stats
        .recent
        .last()
        .and_then(|r| {
            (r.decode_ms > 0.0).then_some(r.completion_tokens as f32 * 1000.0 / r.decode_ms as f32)
        })
        .filter(|v| v.is_finite() && *v > 0.0 && *v < 10000.0);
    let generated_tps = if stats.busy > 0 {
        sample_token_rate(&mut previous.generated, stats.live_tokens, now)
    } else {
        *previous = PreviousTokenCounters::default();
        None
    };
    // RustingStrata's API only exposes live reply tokens; its live prefill rate
    // is captured from the launcher telemetry log when available.
    let speed_tps = generated_tps.or(stats.live_prefill_tps);
    // Prefill TPS: non-cached tokens processed during prefill phase
    let prefill_tps = stats
        .recent
        .last()
        .and_then(|r| {
            let non_cached = r.prompt_tokens.saturating_sub(r.cached_tokens);
            (r.prefill_ms > 0.0 && non_cached > 0)
                .then_some(non_cached as f32 * 1000.0 / r.prefill_ms.max(1.0) as f32)
        })
        .filter(|v| v.is_finite() && *v > 0.0 && *v < 100000.0);
    // Decode TPS from the most recent request
    let decode_tps = stats
        .recent
        .last()
        .and_then(|r| {
            (r.decode_ms > 0.0).then_some(r.completion_tokens as f32 * 1000.0 / r.decode_ms as f32)
        })
        .filter(|v| v.is_finite() && *v > 0.0 && *v < 10000.0);
    let total_tokens = (stats.prompt_tokens as u64).saturating_add(stats.completion_tokens as u64);
    let vram_used = stats.vram.first().copied().unwrap_or(0);
    let vram_total = stats.vram.get(1).copied().unwrap_or(0);
    let device = if stats.device.is_empty() {
        None
    } else {
        Some(stats.device)
    };
    LlmSnapshot {
        server_available: true,
        provider: None,
        model,
        phase: if stats.busy > 0 {
            if generated_tps.is_some() {
                LlmPhase::Tg
            } else {
                LlmPhase::Preparing
            }
        } else if model_loaded {
            LlmPhase::Idle
        } else {
            LlmPhase::NoModel
        },
        progress_pct: None,
        speed_tps,
        final_speed_tps,
        prefill_tps,
        decode_tps,
        total_tokens: if total_tokens > 0 {
            Some(total_tokens)
        } else {
            None
        },
        cached_tokens: if stats.cached_tokens > 0 {
            Some(stats.cached_tokens as u64)
        } else {
            None
        },
        ctx_used: if stats.ctx > 0 {
            Some(stats.ctx as u64)
        } else {
            None
        },
        ctx_total: if stats.ctx_total > 0 {
            Some(stats.ctx_total as u64)
        } else {
            None
        },
        vram_used: if vram_used > 0 { Some(vram_used) } else { None },
        vram_total: if vram_total > 0 {
            Some(vram_total)
        } else {
            None
        },
        uptime_s: if stats.uptime_s > 0 {
            Some(stats.uptime_s)
        } else {
            None
        },
        device,
        tokens_prompt: if stats.prompt_tokens > 0 {
            Some(stats.prompt_tokens as u64)
        } else {
            None
        },
        tokens_decoded: if stats.completion_tokens > 0 {
            Some(stats.completion_tokens as u64)
        } else {
            None
        },
        requests: request_history.rows.clone(),
    }
}

/// Rate shown by compact taskbar surfaces. RustingStrata's stats endpoint does
/// not expose live prefill progress, so use the last measured prefill rate as
/// an explicitly approximate fallback while a request is preparing.
pub fn taskbar_speed(l: &LlmSnapshot) -> Option<(f32, bool)> {
    let measured = l.speed_tps.filter(|v| v.is_finite() && *v >= 0.0);
    match l.phase {
        LlmPhase::Preparing | LlmPhase::Pp => measured
            .map(|rate| (rate, false))
            .or_else(|| l.prefill_tps.filter(|v| v.is_finite() && *v > 0.0).map(|rate| (rate, true))),
        LlmPhase::Tg => measured
            .map(|rate| (rate, false))
            .or_else(|| l.decode_tps.filter(|v| v.is_finite() && *v > 0.0).map(|rate| (rate, true)))
            .or_else(|| l.final_speed_tps.filter(|v| v.is_finite() && *v > 0.0).map(|rate| (rate, true))),
        LlmPhase::Idle => Some((0.0, false)),
        _ => None,
    }
}

fn publish_selected(
    out: &Arc<RwLock<LlmSnapshot>>,
    lm: &Arc<RwLock<LlmSnapshot>>,
    strata: &Arc<RwLock<Option<(Instant, LlmSnapshot)>>>,
    settings: &Arc<RwLock<Settings>>,
    event_tx: Option<&crate::web::api::EventChannel>,
) {
    let preferred = strata.read().ok().and_then(|s| {
        s.as_ref()
            .filter(|(at, _)| at.elapsed() < Duration::from_secs(3))
            .map(|(_, snapshot)| snapshot.clone())
    });
    let fallback = lm.read().ok().map(|s| s.clone()).unwrap_or_default();
    let current = read_settings(settings);
    let (mut selected, provider) = match current.llm_provider {
        LlmProvider::Automatic => match preferred {
            Some(snapshot) => (snapshot, "RustingStrata"),
            None => (fallback, "LM Studio"),
        },
        LlmProvider::LmStudio => (fallback, "LM Studio"),
        LlmProvider::RustingStrata => (
            preferred.unwrap_or(LlmSnapshot {
                server_available: false,
                phase: LlmPhase::Offline,
                ..Default::default()
            }),
            "RustingStrata",
        ),
        LlmProvider::LlamaCpp | LlmProvider::Ollama => (
            preferred.unwrap_or(LlmSnapshot {
                server_available: false,
                phase: LlmPhase::Offline,
                ..Default::default()
            }),
            if current.llm_provider == LlmProvider::LlamaCpp { "llama.cpp" } else { "Ollama" },
        ),
    };
    selected.provider = Some(provider.to_owned());
    if let Ok(mut current) = out.write() {
        *current = selected;
    }
    // Broadcast SSE event to web frontend
    if let Some(ref tx) = event_tx {
        let _ = tx.send(crate::web::api::ApiEvent::Llm);
    }
}

fn read_loaded_models(root: &serde_json::Value) -> Vec<String> {
    root.get("models")
        .and_then(|m| m.as_array())
        .into_iter()
        .flatten()
        .filter(|m| m.get("type").and_then(|x| x.as_str()) == Some("llm"))
        .filter(|m| {
            m.get("loaded_instances")
                .and_then(|x| x.as_array())
                .is_some_and(|a| !a.is_empty())
        })
        .filter_map(|m| m.get("key").and_then(|x| x.as_str()).map(str::to_owned))
        .collect()
}
fn find_lms(configured: &str) -> Option<std::path::PathBuf> {
    let candidates = [
        configured.to_owned(),
        std::env::var("USERPROFILE")
            .map(|p| format!("{p}\\.lmstudio\\bin\\lms.exe"))
            .unwrap_or_default(),
        "lms.exe".into(),
    ];
    candidates
        .iter()
        .filter(|s| !s.is_empty())
        .map(std::path::PathBuf::from)
        .find(|p| p.is_file() || p == std::path::Path::new("lms.exe"))
}

#[cfg(test)]
mod phase_scenario_tests {
    use super::*;

    fn stats(model: Option<&str>, busy: usize, live_tokens: usize) -> RustingStrataStats {
        RustingStrataStats {
            model: model.map(str::to_owned),
            busy,
            live_tokens,
            live_prefill_tps: None,
            cached_tokens: 0,
            prompt_tokens: 0,
            completion_tokens: 0,
            ctx: 0,
            ctx_total: 0,
            vram: Vec::new(),
            uptime_s: 0,
            device: String::new(),
            backend: String::new(),
            recent: Vec::new(),
        }
    }

    #[test]
    fn llm_phase_scenarios_distinguish_loaded_idle_and_missing_model() {
        let now = Instant::now();
        let mut previous = PreviousTokenCounters::default();
        let mut history = RequestHistory::default();
        assert_eq!(
            strata_snapshot_from_stats(
                stats(Some("model-a"), 0, 0),
                &mut previous,
                now,
                &mut history
            )
            .phase,
            LlmPhase::Idle
        );
        assert_eq!(
            strata_snapshot_from_stats(stats(None, 0, 0), &mut previous, now, &mut history).phase,
            LlmPhase::NoModel
        );
        assert_eq!(
            strata_snapshot_from_stats(
                stats(Some("model-a"), 1, 0),
                &mut previous,
                now,
                &mut history
            )
            .phase,
            LlmPhase::Preparing
        );
        previous.generated = Some((0, now - Duration::from_secs(1)));
        assert_eq!(
            strata_snapshot_from_stats(
                stats(Some("model-a"), 1, 10),
                &mut previous,
                now,
                &mut history
            )
            .phase,
            LlmPhase::Tg
        );
    }

    #[test]
    fn request_history_adds_new_completed_rows_once_and_caps_at_thirty() {
        let make = |tokens| RustingStrataRequest {
            model: "model-a".into(),
            completion_tokens: tokens,
            decode_ms: 100.0,
            prefill_ms: 50.0,
            prompt_tokens: 40,
            cached_tokens: 0,
        };
        let a = make(10);
        let b = make(11);
        let c = make(12);
        let mut history = RequestHistory::default();
        history.update(&[a, b], 1000);
        assert_eq!(history.rows.len(), 2);
        history.update(&[make(10), make(11)], 2000);
        assert_eq!(
            history.rows.len(),
            2,
            "polling the same stats must not duplicate requests"
        );
        history.update(&[make(11), c, make(13)], 3000);
        assert_eq!(
            history.rows.len(),
            4,
            "append newly completed requests after overlap"
        );
        for token_count in 14..45 {
            history.update(&[make(token_count)], token_count as u64 * 1000);
        }
        assert_eq!(history.rows.len(), 30);
        assert_eq!(history.rows.last().unwrap().completion_tokens, Some(44));
    }

    #[test]
    fn llm_model_inventory_distinguishes_empty_from_offline() {
        let empty = strata_snapshot_from_models(serde_json::json!({"data": []})).unwrap();
        assert!(empty.server_available);
        assert_eq!(empty.phase, LlmPhase::NoModel);
        let loaded =
            strata_snapshot_from_models(serde_json::json!({"data": [{"id": "model-a"}]})).unwrap();
        assert_eq!(loaded.phase, LlmPhase::Idle);
        assert_eq!(loaded.model.as_deref(), Some("model-a"));
        assert!(strata_snapshot_from_models(serde_json::json!({"error": "offline"})).is_none());
    }

    #[test]
    fn taskbar_phase_labels_are_compact() {
        assert_eq!(
            crate::i18n::llm_phase_label(crate::config::Language::Russian, LlmPhase::Preparing),
            "Подготовка"
        );
        assert_eq!(
            crate::i18n::llm_phase_label(crate::config::Language::Russian, LlmPhase::Idle),
            "Ожидание"
        );
    }
}

#[cfg(test)]
mod external_provider_tests {
    use super::*;
    #[test]
    fn ollama_loaded_and_empty() {
        let loaded = ollama_snapshot(serde_json::json!({"models":[{"name":"qwen3:8b","size_vram":2048}]})).unwrap();
        assert_eq!(loaded.model.as_deref(),Some("qwen3:8b"));
        assert_eq!(loaded.vram_used,Some(2048));
        assert_eq!(loaded.phase,LlmPhase::Idle);
        assert_eq!(ollama_snapshot(serde_json::json!({"models":[]})).unwrap().phase,LlmPhase::NoModel);
        assert!(ollama_snapshot(serde_json::json!({"error":"failed"})).is_none());
    }
    #[test]
    fn llama_slots_are_optional() {
        let models=serde_json::json!({"data":[{"id":"qwen.gguf"}]});
        assert_eq!(llama_cpp_snapshot(models.clone(),None).unwrap().phase,LlmPhase::Idle);
        let active=llama_cpp_snapshot(models,Some(serde_json::json!([{"is_processing":true,"n_past":100,"n_ctx":4096}]))).unwrap();
        assert_eq!(active.phase,LlmPhase::Preparing);
        assert_eq!(active.ctx_used,Some(100));
        assert_eq!(active.ctx_total,Some(4096));
    }
}

#[cfg(test)]
mod extended_external_metrics_tests {
    use super::*;
    #[test]
    fn ollama_context_is_reported_without_inventing_speed() {
        let s = ollama_snapshot(serde_json::json!({"models":[{"name":"qwen:latest","size_vram":1024,"context_length":8192}]})).unwrap();
        assert_eq!(s.ctx_total, Some(8192));
        assert_eq!(s.vram_used, Some(1024));
        assert_eq!(s.speed_tps, None);
    }
    #[test]
    fn llama_metrics_are_optional_and_only_update_supported_fields() {
        let mut s = llama_cpp_snapshot(serde_json::json!({"data":[{"id":"model.gguf"}]}), None).unwrap();
        llama_cpp_metrics(&mut s, "# HELP test\nllamacpp:requests_processing 1\nllamacpp:kv_cache_usage_ratio 0.5\n");
        assert_eq!(s.phase, LlmPhase::Preparing);
        assert_eq!(s.speed_tps, None);
        assert_eq!(s.prefill_tps, None);
    }
}

#[cfg(test)]
mod taskbar_rate_fallback_tests {
    use super::*;
    #[test]
    fn prefill_uses_last_measured_rate_when_live_rate_is_absent() {
        let s = LlmSnapshot { phase: LlmPhase::Pp, prefill_tps: Some(218.5), ..Default::default() };
        assert_eq!(taskbar_speed(&s), Some((218.5, true)));
    }
    #[test]
    fn decode_prefers_live_rate_and_falls_back_to_last_rate() {
        let s = LlmSnapshot { phase: LlmPhase::Tg, decode_tps: Some(75.0), ..Default::default() };
        assert_eq!(taskbar_speed(&s), Some((75.0, true)));
        let live = LlmSnapshot { speed_tps: Some(82.0), ..s };
        assert_eq!(taskbar_speed(&live), Some((82.0, false)));
    }
}
