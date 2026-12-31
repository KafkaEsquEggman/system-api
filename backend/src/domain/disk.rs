use super::percent;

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
