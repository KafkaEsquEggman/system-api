use axum::{Json};
use serde::Serialize;

#[derive(Serialize)]
pub struct HealthDto {
    status: &'static str,
}


pub async fn health() -> Json<HealthDto> {
    Json(HealthDto { status: "ok" })
}