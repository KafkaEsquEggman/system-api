use super::percent;
use crate::domain::disk::Disk;
use crate::domain::network::Network;

#[derive(Debug, Clone)]
pub struct Metrics {
    pub cpu_percent: f32,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub uptime_secs: u64,
    pub temperature_celsius: Option<f32>,
    pub disks: Vec<Disk>,
    pub network: Option<Network>,
}

impl Metrics {
    pub fn memory_percent(&self) -> f32 {
        percent(self.memory_used_bytes, self.memory_total_bytes)
    }
}
