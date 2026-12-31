#[derive(Debug, Clone)]
pub struct Metrics {
    pub cpu_percent: f32,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub uptime_secs: u64,
    pub temperature_celsius: Option<f32>,
    pub disks: Vec<Disk>,
}

impl Metrics {
    pub fn memory_percent(&self) -> f32 {
        percent(self.memory_used_bytes, self.memory_total_bytes)
    }
}

#[derive(Debug, Clone)]
pub struct Disk {
    pub mount_point: String,
    pub used_bytes: u64,
    pub total_bytes: u64,
}

impl Disk {
    pub fn used_percent(&self) -> f32 {
        percent(self.used_bytes, self.total_bytes)
    }
}

fn percent(used: u64, total: u64) -> f32 {
    if total == 0 {
        return 0.0;
    }
    (used as f64 / total as f64 * 100.0) as f32
}
