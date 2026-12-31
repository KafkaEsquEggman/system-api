use std::{collections::HashSet, ffi::OsStr, path::Path, time::Instant};

use sysinfo::{Components, DiskRefreshKind, Disks, Networks, System};

use crate::{
    application::ports::Collector,
    domain::{disk::Disk, metrics::Metrics, network::Network},
};

pub struct SystemCollector {
    system: System,
    components: Option<Components>,
    disks: Option<Disks>,
    networks: Option<Networks>,
    network_read_at: Option<Instant>,
}

impl SystemCollector {
    pub fn new() -> Result<Self, sysinfo::Error> {
        let mut system = System::new()?;
        system.refresh_cpu_usage();
        Ok(Self {
            system,
            components: Components::new_with_refreshed_list().ok(),
            disks: Disks::new_with_refreshed_list().ok(),
            networks: Networks::new_with_refreshed_list().ok(),
            network_read_at: None,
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

    fn read_network(&mut self) -> Option<Network> {
        let networks = self.networks.as_mut()?;
        networks.refresh(true);
        let previous = self.network_read_at.replace(Instant::now())?;

        let mut received = 0;
        let mut sent = 0;
        for (name, data) in networks.iter() {
            if is_physical_network(name) {
                received += data.received();
                sent += data.transmitted();
            }
        }

        Network::from_totals(received, sent, previous.elapsed())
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
            network: self.read_network(),
        }
    }
}

fn is_physical_network(interface: &OsStr) -> bool {
    Path::new("/sys/class/net")
        .join(interface)
        .join("device")
        .exists()
}
