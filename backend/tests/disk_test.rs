use backend::domain::disk::Disk;

fn disk_with_data(used: u64, total: u64) -> Disk {
    Disk {
        mount_point: "/".to_string(),
        used_bytes: used,
        total_bytes: total,
    }
}

#[test]
fn disk_used_percent_is_75_when_three_quarters_are_used() {
    assert_eq!(disk_with_data(3, 4).used_percent(), 75.0);
}
