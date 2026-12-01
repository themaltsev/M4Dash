//! Platform-independent LLM monitoring.
//!
//! Re-exports and extends the original llm module with:
//! - RustingStrata monitoring
//! - LM Studio monitoring
//! - LLM snapshot types

pub use crate::llm::{LlmPhase, LlmSnapshot, start as start_llm};
