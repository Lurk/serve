//! Static file serving: directory, 404/SPA fallback and compression.

use std::path::PathBuf;

use axum::{Router, http::StatusCode};
use tower_http::{
    compression::CompressionLayer,
    services::{ServeDir, ServeFile},
    set_status::SetStatus,
};

#[derive(Debug, Clone)]
pub struct StaticFilesConfig {
    /// Directory to serve.
    pub path: PathBuf,
    /// Page served when no file matches. `None` yields an empty 404.
    pub not_found: Option<PathBuf>,
    /// Serve the `not_found` page with 200 OK (SPA mode).
    pub ok: bool,
    /// Compress responses according to `Accept-Encoding`.
    pub compression: bool,
}

/// Build the router that serves static files for every path.
pub fn static_files_router(config: &StaticFilesConfig) -> Router {
    let serve_dir = ServeDir::new(&config.path);

    let router = if let Some(path) = config.not_found.as_ref() {
        tracing::info!("custom 404 page");
        if config.ok {
            tracing::info!("overriding 404 with 200 OK");
            Router::new().fallback_service(
                serve_dir.fallback(SetStatus::new(ServeFile::new(path), StatusCode::OK)),
            )
        } else {
            Router::new().fallback_service(serve_dir.not_found_service(ServeFile::new(path)))
        }
    } else {
        Router::new().fallback_service(serve_dir)
    };

    if config.compression {
        tracing::info!("compression enabled");
        router.layer(CompressionLayer::new())
    } else {
        router
    }
}
