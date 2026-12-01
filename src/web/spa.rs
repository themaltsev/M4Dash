//! SPA routing support.
//!
//! Handles client-side routing by serving index.html for unknown routes.

use axum::{
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{Html, IntoResponse},
    routing::get,
    Router,
};
use std::sync::Arc;

use super::embed::{has_embedded_dist, get_embedded_dist};

/// Build SPA router (fallback for client-side routes).
pub fn build_spa_router() -> Router {
    if has_embedded_dist() {
        Router::new()
            .route("/*path", get(spa_fallback))
    } else {
        Router::new()
            .route("/*path", get(|| async { "M4Dash — no frontend built yet" }))
    }
}

async fn spa_fallback() -> impl IntoResponse {
    let html = include_str!("../../frontend/dist/index.html");
    (
        [(
            axum::http::header::CONTENT_TYPE,
            HeaderValue::from_static("text/html; charset=utf-8"),
        )],
        Html(html.to_string()),
    )
}
