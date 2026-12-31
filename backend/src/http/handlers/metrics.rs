use axum::{Json, extract::State};

use crate::http::dto::MetricsDto;
use crate::http::state::AppState;

pub async fn get_metrics(State(state): State<AppState>) -> Json<MetricsDto> {
    Json(state.metrics.current().into())
}
