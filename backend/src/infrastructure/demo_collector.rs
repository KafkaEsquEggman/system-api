use crate::{application::ports::Collector, domain::metrics::Metrics};

#[derive(Default)]
pub struct DemoCollector {
    tick: u32,
}

impl Collector for DemoCollector {
    fn collect(&mut self) -> Metrics {
        self.tick = self.tick.wrapping_add(1);
        let wave = (self.tick as f32 / 10.0).sin();

        Metrics {
            cpu_percent: 40.0 + 25.0 * wave,
            memory_used_bytes: 6 * 1024 * 1024 * 1024,
            memory_total_bytes: 16 * 1024 * 1024 * 1024,
            uptime_secs: 3890283023,
            temperature_celsius: Some(65.0),
        }
    }
}
