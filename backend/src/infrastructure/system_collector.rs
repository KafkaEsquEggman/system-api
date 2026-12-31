use sysinfo::{Components, DiskRefreshKind, Disks, System};

use std::collections::HashSet;

use crate::{
    application::ports::Collector,
    domain::metrics::{Disk, Metrics},
};

pub struct SystemCollector {
    system: System,
    components: Option<Components>,
    disks: Option<Disks>,
}

impl SystemCollector {
    pub fn new() -> Result<Self, sysinfo::Error> {
        let mut system = System::new()?;
        system.refresh_cpu_usage();
        Ok(Self {
            system,
            components: Components::new_with_refreshed_list().ok(),
            disks: Disks::new_with_refreshed_list().ok(),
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

    fn read_disks(&mut self) -> Vec<Disk> {
        let Some(disks) = self.disks.as_mut() else {
            return Vec::new();
        };
        disks.refresh_specifics(true, DiskRefreshKind::nothing().with_storage());

        let mut seen = HashSet::new();
        disks
            .iter()
            .filter(|disk| disk.total_space() != 0 && !disk.is_read_only())
            .filter(|disk| seen.insert(disk.name().to_os_string()))
            .map(|disk| Disk {
                mount_point: disk.mount_point().display().to_string(),
                used_bytes: disk.total_space().saturating_sub(disk.available_space()),
                total_bytes: disk.total_space(),
            })
            .collect()
    }
}

impl Collector for SystemCollector {
    fn collect(&mut self) -> Metrics {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();

        Metrics {
            cpu_percent: self.system.global_cpu_usage(),
            memory_used_bytes: self.system.used_memory(),
            memory_total_bytes: self.system.total_memory(),
            uptime_secs: System::uptime().unwrap_or(0),
            temperature_celsius: self.max_temperature(),
            disks: self.read_disks(),
        }
    }
}
