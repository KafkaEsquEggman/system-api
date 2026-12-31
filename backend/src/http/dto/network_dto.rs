use serde::Serialize;

use crate::domain::network::Network;

#[derive(Serialize)]
pub struct NetworkDto {
    received_bytes_per_sec: u64,
    sent_bytes_per_sec: u64,
}

impl From<Network> for NetworkDto {
    fn from(n: Network) -> Self {
        Self {
            received_bytes_per_sec: n.received_bytes_per_sec,
            sent_bytes_per_sec: n.sent_bytes_per_sec,
        }
    }
}
