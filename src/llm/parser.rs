use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::OnceLock,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LlmPhase {
    Loading,
    Preparing,
    Pp,
    Tg,
    Unloading,
    Idle,
    Offline,
    Unknown,
    #[default]
    NoModel,
}
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeEvent {
    pub phase: LlmPhase,
    pub model: Option<String>,
    pub progress_pct: Option<f32>,
    pub speed_tps: Option<f32>,
    pub slot: Option<String>,
    pub final_sample: bool,
    pub tokens_prompt: Option<u64>,
    pub tokens_decoded: Option<u64>,
}
#[derive(Default)]
pub struct LlmParser {
    available: bool,
    loaded_model: Option<String>,
    last_model: Option<String>,
    slots: HashMap<String, RuntimeEvent>,
    lifecycle: Option<RuntimeEvent>,
    final_rates: HashMap<String, f32>,
    last_event: Option<Instant>,
}

fn regex(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("static runtime log pattern"))
}

fn re_unloading() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(&CELL, r"(?i)\b(unloading|unload(?:ing)?\s+model)\b")
}
fn re_loading() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(&CELL, r"(?i)\b(loading|load(?:ing)?\s+model)\b")
}
fn re_preparing() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(
        &CELL,
        r"(?i)\bpreparing\s+(request|prompt|context|kv|generation)\b|\btokeniz(ing|ation)\b|\b(request|task)\b.*\b(started|accepted|queued)\b|\blaunch_slot_\b|\bprocessing\s+task\b",
    )
}
fn re_pp() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(&CELL, r"(?i)\b(prompt processing|processing prompt)\b")
}
fn re_tg() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(
        &CELL,
        r"(?i)\btg_3s\s*=|\btg\s*=\s*\d|\bn_(?:decoded|gen)\s*=\s*\d",
    )
}
fn re_eval() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(&CELL, r"(?i)\|\s*eval time\s*=")
}
fn re_release() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(
        &CELL,
        r"(?i)\b(slot\b.*\b(release|free|reset|idle)|request\b.*\b(cancel|abort|finished|completed|done)|cancel\s+task|stop:\s*cancel)",
    )
}
fn re_model_kv() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(
        &CELL,
        r#"(?i)\bmodel\s*[=:]\s*["']?([A-Za-z0-9][A-Za-z0-9._/-]{2,255})"#,
    )
}
// Current LM Studio/llama.cpp prefix: "[DEBUG] <backend> (llama.cpp) <model-key> pid=1624 ...".
// The model key may carry an instance suffix like "qwen3.8-4b-distill:2".
fn re_model_prefix() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(
        &CELL,
        r"\)\s+([A-Za-z0-9][A-Za-z0-9._/:-]{1,255})\s+pid=\d+",
    )
}
// Fallback: model path inside load_model: loading model 'C:\...\name-Q4_K_M.gguf'.
fn re_model_path() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(
        &CELL,
        r#"(?i)loading\s+model\s+'[^']*[\\/]([^\\/'"]+?)(?:\.gguf|\.safetensors|\.bin)?'"#,
    )
}
// Current slot format: "slot launch_slot_: id  0", "slot print_timing: id  0", "slot release: id  0".
fn re_slot_named() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(&CELL, r"(?i)\bslot\s+[a-z_]+:\s*id\s+(\d+)\b")
}
// Cancel lines: "srv stop: cancel task, id_task = 0".
fn re_slot_task() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(&CELL, r"(?i)\bid_task\s*=\s*(\d+)\b")
}
// Legacy format: "slot=0", "slot 0", "slot #0".
fn re_slot_legacy() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(&CELL, r"(?i)\bslot(?:[_\s-]*id)?\s*(?:[#:= >-]\s*)?(\d+)\b")
}
fn re_progress() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(
        &CELL,
        r"(?i)progress\s*=\s*(\d+(?:\.\d+)?)|(\d+(?:\.\d+)?)\s*%",
    )
}
// Preferred decode rate: "tg_3s =   44.10 t/s" or "tg_3s = 44.10 tokens per second".
fn re_speed_tg3s() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(
        &CELL,
        r"(?i)\btg_3s\s*=\s*(\d+(?:\.\d+)?)\s*(?:tokens?\s+per\s+second|t/s)",
    )
}
fn re_speed() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(
        &CELL,
        r"(?i)(\d+(?:\.\d+)?)\s*(?:tokens?\s+per\s+second|t/s)",
    )
}
fn re_n_tokens() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(&CELL, r"(?i)\bn_tokens\s*=\s*(\d+)")
}
fn re_n_decoded() -> &'static Regex {
    static CELL: OnceLock<Regex> = OnceLock::new();
    regex(&CELL, r"(?i)\bn_(?:decoded|gen)\s*=\s*(\d+)")
}

impl LlmParser {
    pub fn process(&mut self, line: &str) -> Option<RuntimeEvent> {
        let mut event = parse_runtime_line(line)?;
        if event.model.is_none() {
            event.model = self.loaded_model.clone();
        }
        if let (Some(found), Some(canonical)) = (&event.model, &self.loaded_model) {
            if normalize_model(found) == normalize_model(canonical) {
                event.model = Some(canonical.clone());
            }
        }
        if matches!(
            event.phase,
            LlmPhase::Loading
                | LlmPhase::Preparing
                | LlmPhase::Pp
                | LlmPhase::Tg
                | LlmPhase::Unloading
        ) {
            self.last_event = Some(Instant::now());
        }
        let slot = event.slot.clone().unwrap_or_else(|| "anonymous".into());
        match event.phase {
            LlmPhase::Loading | LlmPhase::Preparing | LlmPhase::Unloading => {
                self.lifecycle = Some(event.clone())
            }
            LlmPhase::Pp | LlmPhase::Tg => {
                self.lifecycle = Some(event.clone());
                self.slots.insert(slot, event.clone());
            }
            LlmPhase::Idle => {
                self.slots.remove(&slot);
                if let Some(m) = &event.model {
                    self.last_model = Some(m.clone());
                }
                if event.final_sample {
                    if let (Some(m), Some(v)) = (&event.model, event.speed_tps) {
                        self.final_rates.insert(normalize_model(m), v);
                    }
                }
                if self.slots.is_empty() {
                    self.lifecycle = None;
                }
            }
            _ => {}
        }
        Some(event)
    }
    pub fn set_inventory(&mut self, available: bool, loaded_models: Vec<String>) {
        self.available = available;
        self.loaded_model = if loaded_models.len() == 1 {
            loaded_models.into_iter().next()
        } else {
            None
        };
    }
    pub fn snapshot(&self) -> super::LlmSnapshot {
        let current = self
            .slots
            .values()
            .max_by_key(|e| if e.phase == LlmPhase::Tg { 2 } else { 1 })
            .or(self.lifecycle.as_ref());
        let phase = if let Some(e) = current.filter(|_| {
            self.available
                || self
                    .last_event
                    .is_some_and(|t| t.elapsed() < Duration::from_secs(8))
        }) {
            e.phase
        } else if !self.available {
            LlmPhase::Offline
        } else if self.loaded_model.is_some() {
            LlmPhase::Idle
        } else {
            LlmPhase::NoModel
        };
        let model = if phase == LlmPhase::NoModel {
            None
        } else {
            current
                .and_then(|e| e.model.clone())
                .or_else(|| self.loaded_model.clone())
                .or_else(|| self.last_model.clone())
        };
        let rate = current.and_then(|e| e.speed_tps);
        let final_speed_tps = model
            .as_ref()
            .and_then(|m| self.final_rates.get(&normalize_model(m)).copied());
        super::LlmSnapshot {
            server_available: self.available,
            provider: None,
            model,
            phase,
            progress_pct: current.and_then(|e| e.progress_pct),
            speed_tps: rate,
            final_speed_tps,
            prefill_tps: None,
            decode_tps: None,
            total_tokens: None,
            cached_tokens: None,
            ctx_used: None,
            ctx_total: None,
            vram_used: None,
            vram_total: None,
            uptime_s: None,
            device: None,
            tokens_prompt: current.and_then(|e| e.tokens_prompt),
            tokens_decoded: current.and_then(|e| e.tokens_decoded),
            requests: Vec::new(),
        }
    }
}

pub fn parse_runtime_line(line: &str) -> Option<RuntimeEvent> {
    let phase = if re_unloading().is_match(line) {
        LlmPhase::Unloading
    } else if re_loading().is_match(line) {
        LlmPhase::Loading
    } else if re_preparing().is_match(line) {
        LlmPhase::Preparing
    } else if re_pp().is_match(line) {
        LlmPhase::Pp
    } else if re_tg().is_match(line) {
        LlmPhase::Tg
    } else if re_eval().is_match(line) {
        LlmPhase::Idle
    } else if re_release().is_match(line) {
        LlmPhase::Idle
    } else {
        return None;
    };
    let model = re_model_kv()
        .captures(line)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_owned()))
        .or_else(|| {
            re_model_prefix()
                .captures(line)
                .and_then(|c| c.get(1).map(|m| strip_instance_suffix(m.as_str())))
        })
        .or_else(|| {
            re_model_path()
                .captures(line)
                .and_then(|c| c.get(1).map(|m| m.as_str().to_owned()))
        });
    let slot = re_slot_named()
        .captures(line)
        .and_then(|c| c.get(1).map(|m| format!("slot:{}", m.as_str())))
        .or_else(|| {
            re_slot_task()
                .captures(line)
                .and_then(|c| c.get(1).map(|m| format!("slot:{}", m.as_str())))
        })
        .or_else(|| {
            re_slot_legacy()
                .captures(line)
                .and_then(|c| c.get(1).map(|m| format!("slot:{}", m.as_str())))
        });
    let pct = re_progress()
        .captures(line)
        .and_then(|c| c.get(1).or_else(|| c.get(2))?.as_str().parse::<f32>().ok())
        .filter(|p| *p >= 0.0 && *p <= 100.0);
    let progress_pct = if phase == LlmPhase::Loading || phase == LlmPhase::Pp {
        pct.map(|p| {
            if p <= 1.0 && !line.contains('%') {
                p * 100.0
            } else {
                p
            }
        })
    } else {
        None
    };
    let speed = re_speed_tg3s()
        .captures(line)
        .and_then(|c| c.get(1)?.as_str().parse::<f32>().ok())
        .or_else(|| {
            re_speed()
                .captures(line)
                .and_then(|c| c.get(1)?.as_str().parse::<f32>().ok())
        })
        .filter(|v| *v > 0.0 && *v < 10000.0);
    let tokens_prompt = if phase == LlmPhase::Pp {
        re_n_tokens()
            .captures(line)
            .and_then(|c| c.get(1)?.as_str().parse::<u64>().ok())
    } else {
        None
    };
    let tokens_decoded = re_n_decoded()
        .captures(line)
        .and_then(|c| c.get(1)?.as_str().parse::<u64>().ok());
    Some(RuntimeEvent {
        phase,
        model,
        progress_pct,
        speed_tps: speed,
        slot,
        final_sample: phase == LlmPhase::Idle && line.to_ascii_lowercase().contains("eval time"),
        tokens_prompt,
        tokens_decoded,
    })
}
fn strip_instance_suffix(model: &str) -> String {
    if let Some((base, suffix)) = model.split_once(':') {
        if !base.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()) {
            return base.to_owned();
        }
    }
    model.to_owned()
}

pub fn normalize_model(m: &str) -> String {
    let mut s = strip_instance_suffix(m).trim().to_ascii_lowercase();
    for ext in [".gguf", ".safetensors", ".bin"] {
        s = s.strip_suffix(ext).unwrap_or(&s).to_owned();
    }
    for q in ["-q4_k_m", "-q5_k_m", "-q8_0", "-f16", "-distill"] {
        if s.ends_with(q) {
            s.truncate(s.len() - q.len());
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_actual_runtime_formats() {
        let e=parse_runtime_line("model=qwen3.8-9b-distill slot=0 prompt processing progress = 0.97 | 1942.1 tokens per second").unwrap();
        assert_eq!(e.phase, LlmPhase::Pp);
        assert_eq!(e.progress_pct, Some(97.));
        assert_eq!(e.speed_tps, Some(1942.1));
    }
    #[test]
    fn processing_start_without_rate_stays_pp() {
        let e = parse_runtime_line("model=qwen3.8-4b-distill slot=0 Processing prompt 0%").unwrap();
        assert_eq!(e.phase, LlmPhase::Pp);
        assert_eq!(e.progress_pct, Some(0.));
        assert_eq!(e.speed_tps, None);
    }
    #[test]
    fn same_model_slots_do_not_become_multi() {
        let mut p = LlmParser::default();
        p.set_inventory(true, vec!["qwen3.8-9b-distill".into()]);
        p.process("model=qwen3.8-9b-distill slot=0 tg_3s = 43.76 t/s");
        p.process("model=qwen3.8-9b-Q4_K_M slot=1 tg_3s = 41.25 t/s");
        assert_eq!(
            normalize_model("qwen3.8-9b-Q4_K_M"),
            normalize_model("qwen3.8-9b-distill")
        );
        assert_eq!(p.snapshot().model.as_deref(), Some("qwen3.8-9b-distill"));
    }
    #[test]
    fn preparation_and_prompt_start_are_active_without_offline_gap() {
        let mut p = LlmParser::default();
        p.set_inventory(true, vec!["qwen3.8-4b-distill".into()]);
        p.process("model=qwen3.8-4b-distill slot=0 request started");
        assert_eq!(p.snapshot().phase, LlmPhase::Preparing);
        p.process("model=qwen3.8-4b-distill slot=0 Processing prompt 0%");
        assert_eq!(p.snapshot().phase, LlmPhase::Pp);
        assert_eq!(p.snapshot().progress_pct, Some(0.));
    }
    #[test]
    fn final_speed_survives_slot_release() {
        let mut p = LlmParser::default();
        p.set_inventory(true, vec!["qwen3.8-9b-distill".into()]);
        p.process("model=qwen3.8-9b-distill slot=0 tg_3s = 43.76 t/s");
        p.process("model=qwen3.8-9b-distill slot=0 | eval time = 1.2 s | 44.10 tokens per second");
        let s = p.snapshot();
        assert_eq!(s.phase, LlmPhase::Idle);
        assert_eq!(s.final_speed_tps, Some(44.10));
    }

    // Real lines captured from LM Studio (llama.cpp 2.83.0) on 2026-11-30.
    const PREFIX: &str = "[DEBUG] llama.cpp-win-x86_64-nvidia-cuda13-avx2@2.83.0 (llama.cpp) qwen3.8-4b-distill pid=1624";

    #[test]
    fn current_format_launch_slot_is_preparing() {
        let line = format!("{PREFIX} 0.41.862.030 I slot launch_slot_: id  0 | task 0 | processing task, is_child = 0");
        let e = parse_runtime_line(&line).unwrap();
        assert_eq!(e.phase, LlmPhase::Preparing);
        assert_eq!(e.slot.as_deref(), Some("slot:0"));
        assert_eq!(e.model.as_deref(), Some("qwen3.8-4b-distill"));
    }
    #[test]
    fn current_format_prompt_processing_parses_all_fields() {
        let line = format!("{PREFIX} I slot print_timing: id  0 | task 0 | prompt processing, n_tokens =     20, progress = 0.83, t =   4.48 s / 4.47 tokens per second");
        let e = parse_runtime_line(&line).unwrap();
        assert_eq!(e.phase, LlmPhase::Pp);
        assert_eq!(e.slot.as_deref(), Some("slot:0"));
        assert_eq!(e.model.as_deref(), Some("qwen3.8-4b-distill"));
        assert_eq!(e.progress_pct, Some(83.0));
        assert_eq!(e.speed_tps, Some(4.47));
        assert_eq!(e.tokens_prompt, Some(20));
    }
    #[test]
    fn current_format_decode_line_prefers_tg3s() {
        let line = format!("{PREFIX} 1.02.115.100 I slot print_timing: id  0 | task 0 | n_gen =    100, tg =   45.23 t/s, tg_3s =   44.10 t/s");
        let e = parse_runtime_line(&line).unwrap();
        assert_eq!(e.phase, LlmPhase::Tg);
        assert_eq!(e.slot.as_deref(), Some("slot:0"));
        assert_eq!(e.speed_tps, Some(44.10));
        assert_eq!(e.tokens_decoded, Some(100));
    }
    #[test]
    fn current_format_cancel_clears_slot() {
        let mut p = LlmParser::default();
        p.set_inventory(true, vec!["qwen3.8-4b-distill".into()]);
        let launch = format!("{PREFIX} 0.41.862.030 I slot launch_slot_: id  0 | task 0 | processing task, is_child = 0");
        p.process(&launch);
        let cancel = "[DEBUG] llama.cpp-win-x86_64-nvidia-cuda13-avx2@2.83.0 (llama.cpp) qwen3.8-4b-distill pid=1624 3.11.861.937 W srv          stop: cancel task, id_task = 0";
        let e = p.process(cancel).unwrap();
        assert_eq!(e.phase, LlmPhase::Idle);
        assert_eq!(e.slot.as_deref(), Some("slot:0"));
        assert_eq!(p.snapshot().phase, LlmPhase::Idle);
    }
    #[test]
    fn current_format_final_eval_is_idle_with_speed() {
        let line = format!("{PREFIX} 1.12.400.000 I slot print_timing: id  0 | task 0 | eval time =    5000.00 ms /   100 tokens (   50.00 ms per token,    20.00 tokens per second)");
        let e = parse_runtime_line(&line).unwrap();
        assert_eq!(e.phase, LlmPhase::Idle);
        assert!(e.final_sample);
        assert_eq!(e.speed_tps, Some(20.0));
    }
    #[test]
    fn current_format_model_loaded_line_is_not_a_phase() {
        let line = format!("{PREFIX} 0.36.377.547 I srv  server_run_i: model loaded");
        assert!(parse_runtime_line(&line).is_none());
    }
    #[test]
    fn instance_suffix_is_stripped_from_model_key() {
        let line = "[DEBUG] llama.cpp-win-x86_64-nvidia-cuda13-avx2@2.83.0 (llama.cpp) qwen3.8-4b-distill:2 pid=17552 0.48.090.382 I srv    load_model: initializing, n_slots = 1";
        // Not a phase line, so parse returns None; exercise via a phase line instead.
        assert!(parse_runtime_line(line).is_none());
        let launch = "[DEBUG] llama.cpp-win-x86_64-nvidia-cuda13-avx2@2.83.0 (llama.cpp) qwen3.8-4b-distill:2 pid=17552 0.52.558.496 I slot launch_slot_: id  0 | task 3 | processing task, is_child = 0";
        let e = parse_runtime_line(launch).unwrap();
        assert_eq!(e.model.as_deref(), Some("qwen3.8-4b-distill"));
        assert_eq!(
            normalize_model("qwen3.8-4b-distill:2"),
            normalize_model("qwen3.8-4b-distill")
        );
    }
    #[test]
    fn current_format_loading_model_extracts_name() {
        let line = "[DEBUG] llama.cpp-win-x86_64-nvidia-cuda13-avx2@2.83.0 (llama.cpp) qwen3.8-4b-distill pid=1624 0.00.170.817 I srv    load_model: loading model 'C:\\Users\\user\\.lmstudio\\models\\empero-ai\\Qwen3.8-4B-Distill-GGUF\\Qwen3.8-4B-Q4_K_M.gguf'";
        let e = parse_runtime_line(line).unwrap();
        assert_eq!(e.phase, LlmPhase::Loading);
        assert_eq!(e.model.as_deref(), Some("qwen3.8-4b-distill"));
    }
    #[test]
    fn full_request_cycle_tracks_phases() {
        let mut p = LlmParser::default();
        p.set_inventory(true, vec!["qwen3.8-4b-distill".into()]);
        p.process(&format!("{PREFIX} 0.41.862.030 I slot launch_slot_: id  0 | task 0 | processing task, is_child = 0"));
        assert_eq!(p.snapshot().phase, LlmPhase::Preparing);
        p.process(&format!("{PREFIX} I slot print_timing: id  0 | task 0 | prompt processing, n_tokens =     20, progress = 0.83, t =   4.48 s / 4.47 tokens per second"));
        let s = p.snapshot();
        assert_eq!(s.phase, LlmPhase::Pp);
        assert_eq!(s.progress_pct, Some(83.0));
        p.process(&format!("{PREFIX} 1.02.115.100 I slot print_timing: id  0 | task 0 | n_gen =    100, tg =   45.23 t/s, tg_3s =   44.10 t/s"));
        let s = p.snapshot();
        assert_eq!(s.phase, LlmPhase::Tg);
        assert_eq!(s.speed_tps, Some(44.10));
        assert_eq!(s.tokens_decoded, Some(100));
        p.process(&format!("{PREFIX} 1.12.400.000 I slot print_timing: id  0 | task 0 | eval time =    5000.00 ms /   100 tokens (   50.00 ms per token,    20.00 tokens per second)"));
        let s = p.snapshot();
        assert_eq!(s.phase, LlmPhase::Idle);
        assert_eq!(s.final_speed_tps, Some(20.0));
    }
}
