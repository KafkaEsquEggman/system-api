use backend::domain::metrics::{Disk, Metrics};

fn metrics_with_memory(used: u64, total: u64) -> Metrics {
    Metrics {
        cpu_percent: 0.0,
        memory_used_bytes: used,
        memory_total_bytes: total,
        uptime_secs: 0,
        temperature_celsius: None,
        disks: Vec::new(),
    }
}

fn disk_with_data(used: u64, total: u64) -> Disk {
    Disk {
        mount_point: "/".to_string(),
        used_bytes: used,
        total_bytes: total,
    }
}

#[test]
fn memory_percent_is_zero_when_total_is_zero() {
    assert_eq!(metrics_with_memory(0, 0).memory_percent(), 0.0);
}

#[test]
fn memory_percent_is_25_when_a_quarter_is_used() {
    assert_eq!(metrics_with_memory(4, 16).memory_percent(), 25.0);
}

#[test]
fn memory_percent_is_100_when_all_memory_is_used() {
    assert_eq!(metrics_with_memory(16, 16).memory_percent(), 100.0);
}

#[test]
fn disk_used_percent_is_75_when_three_quarters_are_used() {
    assert_eq!(disk_with_data(3, 4).used_percent(), 75.0);
}
