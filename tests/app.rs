//! Tests for the assembled router: layer order and static file behavior.

use std::path::Path;
use std::sync::Arc;

use axum::{
    Router,
    body::{Body, Bytes},
    http::{Request, StatusCode, header},
    response::Response,
    routing::get,
};
use http_body_util::BodyExt;
use serve::{
    ProxyRoute, StaticFilesConfig, build_app,
    stats::{RecorderHandle, StatsRecorderLayer, SystemClock},
};
use tower::ServiceExt;

const PAGE_LEN: usize = 10_000;

fn site() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("page.html"), "a".repeat(PAGE_LEN)).unwrap();
    std::fs::write(dir.path().join("404.html"), "missing").unwrap();
    dir
}

fn config(dir: &Path) -> StaticFilesConfig {
    StaticFilesConfig {
        path: dir.to_path_buf(),
        not_found: None,
        ok: false,
        compression: true,
    }
}

async fn get_gzip(app: Router, uri: &str) -> Response {
    let req = Request::builder()
        .uri(uri)
        .header(header::ACCEPT_ENCODING, "gzip")
        .body(Body::empty())
        .unwrap();
    app.oneshot(req).await.unwrap()
}

async fn body(resp: Response) -> Bytes {
    resp.into_body().collect().await.unwrap().to_bytes()
}

#[tokio::test]
async fn compression_follows_config() {
    let dir = site();
    let mut cfg = config(dir.path());

    let resp = get_gzip(build_app(&cfg, &[], None, None), "/page.html").await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(resp.headers()[header::CONTENT_ENCODING], "gzip");

    cfg.compression = false;
    let resp = get_gzip(build_app(&cfg, &[], None, None), "/page.html").await;
    assert!(!resp.headers().contains_key(header::CONTENT_ENCODING));
    assert_eq!(body(resp).await.len(), PAGE_LEN);
}

#[tokio::test]
async fn missing_file_without_page_is_empty_404() {
    let dir = site();
    let resp = get_gzip(build_app(&config(dir.path()), &[], None, None), "/nope").await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    assert!(body(resp).await.is_empty());
}

#[tokio::test]
async fn missing_file_serves_page_with_configured_status() {
    let dir = site();
    for (ok, status) in [(false, StatusCode::NOT_FOUND), (true, StatusCode::OK)] {
        let cfg = StaticFilesConfig {
            not_found: Some(dir.path().join("404.html")),
            ok,
            ..config(dir.path())
        };
        let resp = get_gzip(build_app(&cfg, &[], None, None), "/nope").await;
        assert_eq!(resp.status(), status);
        assert_eq!(body(resp).await, "missing");
    }
}

#[tokio::test]
async fn proxied_response_is_not_compressed() {
    let upstream = Router::new().route("/data", get(|| async { "b".repeat(PAGE_LEN) }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });

    let dir = site();
    let route = ProxyRoute {
        path: "/api".to_string(),
        upstream: format!("http://{addr}"),
        strip_prefix: true,
    };
    let app = build_app(&config(dir.path()), &[route], None, None);
    // The proxy handler extracts the peer address, which `oneshot` doesn't set.
    let app = app.layer(axum::extract::connect_info::MockConnectInfo(
        std::net::SocketAddr::from(([127, 0, 0, 1], 1234)),
    ));

    let resp = get_gzip(app, "/api/data").await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(!resp.headers().contains_key(header::CONTENT_ENCODING));
    assert_eq!(body(resp).await.len(), PAGE_LEN);
}

#[tokio::test]
async fn recorder_counts_compressed_bytes() {
    let dir = site();
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    let recorder = RecorderHandle::new(tx, Arc::new(SystemClock), Arc::from("/_stats"));
    let app = build_app(
        &config(dir.path()),
        &[],
        None,
        Some(StatsRecorderLayer::new(recorder)),
    );

    let sent = body(get_gzip(app, "/page.html").await).await.len();
    assert!(sent < PAGE_LEN);
    let event = rx.recv().await.unwrap();
    assert_eq!(event.bytes, u64::try_from(sent).unwrap());
}
