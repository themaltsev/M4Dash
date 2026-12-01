//! Ring-buffer history for sensor metrics.
//!
//! Prevents unbounded memory growth. Each buffer has a fixed capacity.

use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::RwLock;

/// History buffer with fixed capacity.
#[derive(Clone)]
pub struct HistoryBuffer {
    data: Arc<RwLock<VecDeque<f32>>>,
    capacity: usize,
}

impl HistoryBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            data: Arc::new(RwLock::new(VecDeque::with_capacity(capacity))),
            capacity,
        }
    }

    pub async fn push(&self, value: f32) {
        let mut buf = self.data.write().await;
        buf.push_back(value);
        while buf.len() > self.capacity {
            buf.pop_front();
        }
    }

    pub async fn get(&self) -> VecDeque<f32> {
        self.data.read().await.clone()
    }

    pub async fn len(&self) -> usize {
        self.data.read().await.len()
    }
}

/// History for CPU metrics.
pub type CpuHistory = HistoryBuffer;

/// History for GPU metrics.
pub type GpuHistory = HistoryBuffer;

/// History for RAM metrics.
pub type RamHistory = HistoryBuffer;

/// History for network RX metrics.
pub type NetRxHistory = HistoryBuffer;

/// History for network TX metrics.
pub type NetTxHistory = HistoryBuffer;

/// History for LLM TPS metrics.
pub type LlmTpsHistory = HistoryBuffer;
