use axum::{Router, routing::get};

use super::{handlers, state::AppState};

pub fn build(state: AppState) -> Router {
    Router::new()
        .route("/api/metrics", get(handlers::metrics::get_metrics))
        .route("/api/health", get(handlers::health::health))
        .route("/api/stream", get(handlers::stream::stream_metrics))
        .with_state(state)
}
