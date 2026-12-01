//! Static file serving for the embedded frontend.
//!
//! Serves the Nuxt 4 build output as static files.
//! Falls back to the API router if no embedded dist exists.

use axum::{
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
    routing::get_service,
    Router,
};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::services::ServeDir;

use super::api::AppState;
use super::embed::{has_embedded_dist, get_embedded_dist};

/// Build the full router (API + static files).
pub fn build_full_router(state: Arc<AppState>) -> Router {
    let api = super::api::build_router(state);

    if has_embedded_dist() {
        // Serve static files from embedded dist
        let static_files = get_service(ServeDir::new(get_embedded_dist()));
        api.fallback_service(static_files)
    } else {
        // No embedded dist — serve API only
        api
    }
}

/// Build the static-only router (for the web server mode).
pub fn build_static_router() -> Router {
    if has_embedded_dist() {
        get_service(ServeDir::new(get_embedded_dist())).into_router()
    } else {
        Router::new()
            .route("/", axum::routing::get(|| async { "M4Dash — no frontend built yet" }))
    }
}

/// Check if embedded dist exists (for conditional compilation).
pub fn has_embedded_dist() -> bool {
    std::path::Path::new(get_embedded_dist()).exists()
}
