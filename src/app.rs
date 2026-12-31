//! Assembles the full application router from its parts.

use axum::Router;
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::Level;

use crate::{
    proxy::{ProxyRoute, ProxyState, build_client, proxy_router},
    static_files::{StaticFilesConfig, static_files_router},
    stats::StatsRecorderLayer,
};

/// Wire stats, proxy routes and static files into one router.
///
/// Compression wraps static files only. The recorder sits outside it, so it
/// counts bytes as sent to the client, and tracing is outermost.
pub fn build_app(
    static_files: &StaticFilesConfig,
    proxy: &[ProxyRoute],
    stats_router: Option<Router>,
    recorder: Option<StatsRecorderLayer>,
) -> Router {
    let mut app = Router::new();

    if let Some(sr) = stats_router {
        app = app.merge(sr);
    }

    if !proxy.is_empty() {
        let client = build_client();
        for route in proxy {
            tracing::info!(
                "proxying {} -> {} (strip_prefix: {})",
                route.path,
                route.upstream,
                route.strip_prefix
            );
            let state = ProxyState::new(
                client.clone(),
                route.upstream.clone(),
                route.path.clone(),
                route.strip_prefix,
            );
            app = app.nest(&route.path, proxy_router(state));
        }
    }

    app = app.fallback_service(static_files_router(static_files));

    if let Some(layer) = recorder {
        app = app.layer(layer);
    }

    app.layer(
        TraceLayer::new_for_http()
            .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
            .on_response(
                DefaultOnResponse::new()
                    .level(Level::INFO)
                    .latency_unit(tower_http::LatencyUnit::Micros)
                    .include_headers(true),
            ),
    )
}
