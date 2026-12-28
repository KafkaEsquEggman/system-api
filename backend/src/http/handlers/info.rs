use crate::http::state::AppState;
use axum::{Json, extract::State};
use serde::Serialize;

#[derive(Serialize)]
pub struct InfoDto {
    demo: bool,
}

pub async fn get_info(State(state): State<AppState>) -> Json<InfoDto> {
    Json(InfoDto { demo: state.demo })
}
