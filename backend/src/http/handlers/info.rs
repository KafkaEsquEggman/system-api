use axum::{Json,extract::State};
use serde::Serialize;
use crate::http::state::AppState;

#[derive(Serialize)]
pub struct InfoDto {
    demo: bool
}

pub async fn get_info(State(state): State<AppState>) -> Json<InfoDto> {
    Json(InfoDto { demo: state.demo })
}