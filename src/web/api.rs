//! Local HTTP API (Axum) + SSE for the web frontend.
//!
//! Proposed address: http://127.0.0.1:17856
//!
//! Endpoints:
//! - GET /api/v1/status
//! - GET /api/v1/platform
//! - GET /api/v1/capabilities
//! - GET /api/v1/sensors
//! - GET /api/v1/llm
//! - GET /api/v1/settings
//! - PATCH /api/v1/settings
//! - GET /api/v1/events (SSE)
//! - GET /api/v1/version

use axum::{
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode},
    response::Sse,
    routing::{get, patch, get_service},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use futures::StreamExt;

/// Application state shared across handlers.
pub struct AppState {
    pub snapshot: Arc<tokio::sync::RwLock<crate::core::sensors::Snapshot>>,
    pub extra: Arc<tokio::sync::RwLock<crate::core::sensors::ExtraSnapshot>>,
    pub llm_snapshot: Arc<tokio::sync::RwLock<crate::core::llm::LlmSnapshot>>,
    pub settings: Arc<tokio::sync::RwLock<crate::config::Settings>>,
    pub version: String,
    pub platform: String,
    pub capabilities: crate::core::sensors::Capabilities,
    pub event_tx: EventChannel,
}

/// SSE event channel type alias.
pub type EventChannel = tokio::sync::broadcast::Sender<ApiEvent>;

/// Create a new SSE event channel.
pub fn new_event_channel() -> (EventChannel, tokio::sync::broadcast::Receiver<ApiEvent>) {
    tokio::sync::broadcast::channel(64)
}

/// SSE event types.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type")]
pub enum ApiEvent {
    #[serde(rename = "sensors")]
    Sensors,
    #[serde(rename = "llm")]
    Llm,
    #[serde(rename = "settings")]
    Settings,
}

/// Build the API router.
pub fn build_router(state: Arc<AppState>) -> Router {
    let cors = CorsLayer::new()
        .allow_methods([axum::http::Method::GET, axum::http::Method::PATCH])
        .allow_headers([axum::http::header::HOST, axum::http::header::ORIGIN])
        .allow_origin(Any);

    Router::new()
        .route("/api/v1/status", get(handler_status))
        .route("/api/v1/platform", get(handler_platform))
        .route("/api/v1/capabilities", get(handler_capabilities))
        .route("/api/v1/sensors", get(handler_sensors))
        .route("/api/v1/llm", get(handler_llm))
        .route("/api/v1/settings", get(handler_settings).patch(handler_patch_settings))
        .route("/api/v1/events", get(handler_events))
        .route("/api/v1/version", get(handler_version))
        .with_state(state)
        .layer(cors)
}

/// Start the HTTP server. Returns the bound address.
pub async fn start_server(state: Arc<AppState>) -> Result<SocketAddr, String> {
    let addr = SocketAddr::from(([127, 0, 0, 1], 17856));
    let router = build_router(state);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .map_err(|e| format!("Failed to bind to 127.0.0.1:17856: {e}"))?;
    let bound_addr = listener.local_addr().map_err(|e| format!("Failed to get local addr: {e}"))?;

    // Check if port is already in use
    if bound_addr.port() != 17856 {
        return Err(format!(
            "Port 17856 is occupied. Bound to {bound_addr} instead."
        ));
    }

    tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });

    Ok(bound_addr)
}

// --- Handlers ---

async fn handler_status(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let snapshot = state.snapshot.read().await;
    let extra = state.extra.read().await;
    let llm = state.llm_snapshot.read().await;
    let settings = state.settings.read().await;

    let snapshot_clone = snapshot.clone();
    let extra_clone = extra.clone();
    let llm_clone = llm.clone();
    let settings_clone = settings.clone();

    serde_json::json!({
        "version": state.version,
        "platform": state.platform,
        "uptime_ms": std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0),
        "snapshot": {
            "cpu_usage": snapshot_clone.cpu_usage,
            "ram_used_gb": snapshot_clone.ram_used_bytes as f64 / 1_073_741_824.0,
            "ram_total_gb": snapshot_clone.ram_total_bytes as f64 / 1_073_741_824.0,
            "gpu_utilization": snapshot_clone.gpu_utilization_pct,
            "gpu_temp": snapshot_clone.gpu_temp_c,
            "vram_used_mb": snapshot_clone.vram_used_mib,
            "vram_total_mb": snapshot_clone.vram_total_mib,
            "disks": snapshot_clone.disks.len(),
            "networks": snapshot_clone.networks.len(),
            "sampled_at": snapshot_clone.sampled_unix_ms,
        },
        "extra": {
            "cpu_temp": extra_clone.cpu_temperature_c,
            "motherboard": extra_clone.motherboard_name,
            "provider_error": extra_clone.provider_error,
        },
        "llm": {
            "model": llm_clone.model,
            "phase": llm_clone.phase,
            "speed_tps": llm_clone.speed_tps,
            "prefill_tps": llm_clone.prefill_tps,
            "decode_tps": llm_clone.decode_tps,
            "server_available": llm_clone.server_available,
        },
        "settings": {
            "language": settings_clone.language,
            "theme_mode": settings_clone.theme_mode,
            "accent_color": settings_clone.accent_color,
            "surface_opacity": settings_clone.surface_opacity,
            "glass_intensity": settings_clone.glass_intensity,
            "backdrop_type": settings_clone.backdrop_type,
            "refresh_ms": settings_clone.refresh_ms,
        },
    })
}

async fn handler_platform(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    serde_json::json!({
        "platform": state.platform,
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "version": state.version,
    })
}

async fn handler_capabilities(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    serde_json::json!({
        "capabilities": state.capabilities,
    })
}

async fn handler_sensors(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let snapshot = state.snapshot.read().await;
    let extra = state.extra.read().await;
    serde_json::json!({
        "snapshot": snapshot.clone(),
        "extra": extra.clone(),
    })
}

async fn handler_llm(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let llm = state.llm_snapshot.read().await;
    serde_json::json!({
        "llm": llm.clone(),
    })
}

async fn handler_settings(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let settings = state.settings.read().await;
    serde_json::json!({
        "settings": settings.clone(),
    })
}

#[derive(Deserialize)]
struct PatchSettings {
    #[serde(default)]
    accent_color: Option<[u8; 3]>,
    #[serde(default)]
    surface_opacity: Option<f32>,
    #[serde(default)]
    glass_intensity: Option<f32>,
    #[serde(default)]
    backdrop_type: Option<String>,
    #[serde(default)]
    theme_mode: Option<String>,
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    refresh_ms: Option<u64>,
}

async fn handler_patch_settings(
    State(state): State<Arc<AppState>>,
    Json(patch): Json<PatchSettings>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let mut settings = state.settings.write().await;

    if let Some(accent) = patch.accent_color {
        settings.accent_color = accent;
    }
    if let Some(opacity) = patch.surface_opacity {
        settings.surface_opacity = opacity;
    }
    if let Some(intensity) = patch.glass_intensity {
        settings.glass_intensity = intensity;
    }
    if let Some(ref backdrop) = patch.backdrop_type {
        settings.backdrop_type = match backdrop.to_lowercase().as_str() {
            "auto" => crate::config::BackdropType::Auto,
            "none" => crate::config::BackdropType::None,
            "glass" => crate::config::BackdropType::Glass,
            "acrylic" => crate::config::BackdropType::Acrylic,
            "mica" => crate::config::BackdropType::Mica,
            "solid" => crate::config::BackdropType::Solid,
            _ => return Err((StatusCode::BAD_REQUEST, format!("Invalid backdrop_type: {backdrop}"))),
        };
    }
    if let Some(ref theme) = patch.theme_mode {
        settings.theme_mode = match theme.to_lowercase().as_str() {
            "system" => crate::config::ThemeMode::System,
            "light" => crate::config::ThemeMode::Light,
            "dark" => crate::config::ThemeMode::Dark,
            _ => return Err((StatusCode::BAD_REQUEST, format!("Invalid theme_mode: {theme}"))),
        };
    }
    if let Some(ref lang) = patch.language {
        settings.language = crate::core::settings::parse_language(lang);
    }
    if let Some(refresh) = patch.refresh_ms {
        if refresh >= 100 {
            settings.refresh_ms = refresh as u32;
        }
    }

    // Save settings
    if let Err(e) = settings.save() {
        return Err((StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to save settings: {e}")));
    }

    // Notify SSE clients
    let _ = state.event_tx.send(ApiEvent::Settings);

    Ok(Json(serde_json::json!({
        "settings": settings,
        "message": "Settings updated",
    })))
}

async fn handler_events(State(state): State<Arc<AppState>>) -> impl axum::response::IntoResponse {
    let (tx, rx) = tokio::sync::mpsc::channel(64);
    let event_tx = state.event_tx.clone();
    tokio::spawn(async move {
        let mut rx = event_tx.subscribe();
        loop {
            match rx.recv().await {
                Ok(event) => {
                    if tx.send(event).await.is_err() {
                        break;
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                    tracing::warn!("SSE lagged by {n} events");
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
    });
    axum::response::Sse::new(rx).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(std::time::Duration::from_secs(15))
            .text("keepalive"),
    )
}

async fn handler_version(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    serde_json::json!({
        "version": state.version,
        "platform": state.platform,
    })
}
