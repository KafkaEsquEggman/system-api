use serde::Serialize;

use crate::domain::metrics::Metrics;
use crate::http::dto::{disk_dto::DiskDto, network_dto::NetworkDto};

#[derive(Serialize)]
pub struct MetricsDto {
    cpu_percent: f32,
    memory_used_bytes: u64,
    memory_total_bytes: u64,
    memory_percent: f32,
    uptime_secs: u64,
    temperature_celsius: Option<f32>,
    disks: Vec<DiskDto>,
    network: Option<NetworkDto>,
}

impl From<Metrics> for MetricsDto {
    fn from(m: Metrics) -> Self {
        Self {
            memory_percent: m.memory_percent(),
            cpu_percent: m.cpu_percent,
            memory_used_bytes: m.memory_used_bytes,
            memory_total_bytes: m.memory_total_bytes,
            uptime_secs: m.uptime_secs,
            temperature_celsius: m.temperature_celsius,
            disks: m.disks.into_iter().map(DiskDto::from).collect(),
            network: m.network.map(NetworkDto::from),
        }
    }
}
