use std::{path::Path, time::Duration};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header::CONTENT_TYPE},
    response::Response,
};
use backend::{
    application::metrics_service::MetricsService,
    http::{router, state::AppState},
    infrastructure::demo_collector::DemoCollector,
};
use serde_json::{Value, json};
use tower::ServiceExt;

fn app(demo: bool) -> Router {
    let collector = Box::new(DemoCollector::default());
    let metrics = MetricsService::start(collector, Duration::from_secs(1));

    router::build(AppState { metrics, demo }, Path::new("does-not-exist"))
}

async fn get(path: &str) -> Response {
    get_from(app(true), path).await
}

async fn get_from(app: Router, path: &str) -> Response {
    let request = Request::get(path).body(Body::empty()).unwrap();
    app.oneshot(request).await.unwrap()
}

async fn json_body(response: Response) -> Value {
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn health_returns_ok() {
    let response = get("/api/health").await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await, json!({ "status": "ok" }));
}

#[tokio::test]
async fn metrics_returns_all_fields() {
    let response = get("/api/metrics").await;
    assert_eq!(response.status(), StatusCode::OK);

    let body = json_body(response).await;
    for field in [
        "cpu_percent",
        "memory_used_bytes",
        "memory_total_bytes",
        "memory_percent",
        "uptime_secs",
        "temperature_celsius",
        "disks",
        "network",
    ] {
        assert!(body.get(field).is_some(), "missing field: {field}");
    }
}

#[tokio::test]
async fn stream_is_server_sent_events() {
    // The body never ends, so only the headers are checked.
    let response = get("/api/stream").await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[CONTENT_TYPE], "text/event-stream");
}

#[tokio::test]
async fn unknown_route_returns_404() {
    let response = get("/api/nope").await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn info_reports_the_configured_mode() {
    for demo in [true, false] {
        let response = get_from(app(demo), "/api/info").await;

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(json_body(response).await, json!({ "demo": demo }));
    }
}
