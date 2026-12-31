use std::time::Duration;

use backend::domain::network::Network;

#[test]
fn network_speed_is_the_bytes_divided_by_the_elapsed_time() {
    assert_eq!(
        Network::from_totals(3000, 1000, Duration::from_secs(2)),
        Some(Network {
            received_bytes_per_sec: 1500,
            sent_bytes_per_sec: 500,
        })
    );
}

#[test]
fn network_speed_is_unknown_when_no_time_has_passed() {
    assert_eq!(Network::from_totals(3000, 1000, Duration::ZERO), None);
}
