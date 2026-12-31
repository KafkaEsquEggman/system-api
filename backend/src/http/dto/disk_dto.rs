use serde::Serialize;

use crate::domain::disk::Disk;

#[derive(Serialize)]
pub struct DiskDto {
    pub mount_point: String,
    pub used_bytes: u64,
    pub total_bytes: u64,
    pub used_percent: f32,
}

impl From<Disk> for DiskDto {
    fn from(d: Disk) -> Self {
        Self {
            used_percent: d.used_percent(),
            mount_point: d.mount_point,
            used_bytes: d.used_bytes,
            total_bytes: d.total_bytes,
        }
    }
}
