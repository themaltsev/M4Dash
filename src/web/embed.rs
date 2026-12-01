//! Embed static frontend into the Rust binary.
//!
//! Uses `include_bytes!` to embed the Nuxt 4 build output.
//! The build process copies the output to `assets/dist/` before compilation.

use std::path::Path;

/// Path to the embedded frontend build (Nuxt 4 static output).
pub const EMBEDDED_DIST: &str = "frontend/.output/public";

/// Check if the embedded dist exists.
pub fn has_embedded_dist() -> bool {
    Path::new(EMBEDDED_DIST).exists()
}

/// Get the embedded dist path.
pub fn get_embedded_dist() -> &'static str {
    EMBEDDED_DIST
}

/// Build command for the frontend (Nuxt 4 SSG).
pub const GENERATE_CMD: &str = "cd frontend && npm run generate";

/// Dev command.
pub const DEV_CMD: &str = "cd frontend && npm run dev";

/// Copy generated output to assets/dist for legacy embed path.
pub const COPY_DIST_CMD: &str = "cd frontend && npm run generate && cp -r .output/public ../assets/dist";
