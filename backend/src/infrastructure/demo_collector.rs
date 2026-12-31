use crate::{
    application::ports::Collector,
    domain::{disk::Disk, metrics::Metrics, network::Network},
};

const GIB: u64 = 1024 * 1024 * 1024;
const MIB: f64 = 1024.0 * 1024.0;

#[derive(Default)]
pub struct DemoCollector {
    tick: u32,
}

impl Collector for DemoCollector {
    fn collect(&mut self) -> Metrics {
        self.tick = self.tick.wrapping_add(1);
        let wave = (self.tick as f32 / 10.0).sin();
        let memory_used_gib = 5.0 + f64::from(wave);

        Metrics {
            cpu_percent: 40.0 + 25.0 * wave,
            memory_used_bytes: (memory_used_gib * GIB as f64) as u64,
            memory_total_bytes: 16 * GIB,
            uptime_secs: 12 * 24 * 3600 + 15 * 3600 + 200 + u64::from(self.tick),
            temperature_celsius: Some(60.0 + 5.0 * wave),
            disks: vec![
                Disk {
                    mount_point: "/".to_string(),
                    used_bytes: 78 * GIB,
                    total_bytes: 120 * GIB,
                },
                Disk {
                    mount_point: "/mnt/media".to_string(),
                    used_bytes: 1690 * GIB,
                    total_bytes: 1863 * GIB,
                },
            ],
            network: Some(Network {
                received_bytes_per_sec: ((3.0 + f64::from(wave)) * MIB) as u64,
                sent_bytes_per_sec: ((0.8 + 0.3 * f64::from(wave)) * MIB) as u64,
            }),
        }
    }
}
