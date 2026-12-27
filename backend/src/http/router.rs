use axum::{Router, routing::get};

use super::{handlers, state::AppState};

pub fn build(state: AppState) -> Router {
    Router::new()
        .route("/api/metrics", get(handlers::metrics::get_metrics))
        .with_state(state)
        .route("/api/health", get(handlers::health::health))
}
