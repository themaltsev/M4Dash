//! Web frontend integration.
//!
//! This module handles:
//! - Embedding the Nuxt 4 static build into the Rust binary
//! - SPA routing
//! - Static asset serving
//! - Fallback to egui UI if no browser available

pub mod api;
pub mod embed;
pub mod serve;
pub mod spa;
