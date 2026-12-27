use sysinfo::{Components, System};

use crate::{application::ports::Collector, domain::metrics::Metrics};

pub struct SystemCollector {
    system: System,
    components: Option<Components>,
}

impl SystemCollector {
    pub fn new() -> Result<Self, sysinfo::Error> {
        let mut system = System::new()?;
        system.refresh_cpu_usage();
        Ok(Self {
            system,
            components: Components::new_with_refreshed_list().ok(),
        })
    }

    fn max_temperature(&mut self) -> Option<f32> {
        let components = self.components.as_mut()?;
        components.refresh(false);

        let mut max: Option<f32> = None;
        for component in components.iter() {
            if let Some(temp) = component.temperature() {
                max = Some(max.map_or(temp, |m| m.max(temp)));
            }
        }
        max
    }
}

impl Collector for SystemCollector {
    fn collect(&mut self) -> Metrics {
        // refresca CPU i memòria, i omple Metrics
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();

        Metrics {
            cpu_percent: self.system.global_cpu_usage(),
            memory_used_bytes: self.system.used_memory(),
            memory_total_bytes: self.system.total_memory(),
            uptime_secs: System::uptime().unwrap_or(0),
            temperature_celsius: self.max_temperature(),
        }
    }
}
