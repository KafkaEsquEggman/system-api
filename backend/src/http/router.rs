use axum::{Router, routing::get};
use std::path::Path;
use tower_http::services::ServeDir;

use super::{handlers, state::AppState};

pub fn build(state: AppState, static_dir: &Path) -> Router {
    Router::new()
        .route("/api/metrics", get(handlers::metrics::get_metrics))
        .route("/api/health", get(handlers::health::health))
        .route("/api/stream", get(handlers::stream::stream_metrics))
        .route("/api/info", get(handlers::info::get_info))
        .with_state(state)
        .fallback_service(ServeDir::new(static_dir))
}
