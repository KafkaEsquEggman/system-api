use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub struct Network {
    pub received_bytes_per_sec: u64,
    pub sent_bytes_per_sec: u64,
}

impl Network {
    pub fn from_totals(received: u64, sent: u64, elapsed: Duration) -> Option<Self> {
        let elapsed_secs_f64 = elapsed.as_secs_f64();

        if elapsed_secs_f64 == 0.0 {
            None
        } else {
            Some(Network {
                received_bytes_per_sec: (received as f64 / elapsed_secs_f64) as u64,
                sent_bytes_per_sec: (sent as f64 / elapsed_secs_f64) as u64,
            })
        }
    }
}
