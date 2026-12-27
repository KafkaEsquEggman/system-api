#[derive(Debug, Clone)]
pub struct Metrics {
    pub cpu_percent: f32,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub uptime_secs: u64,
    pub temperature_celsius: Option<f32>,
}

impl Metrics {
    pub fn memory_percent(&self) -> f32 {
        if self.memory_total_bytes == 0 {
            return 0.0;
        }
        (self.memory_used_bytes as f64 / self.memory_total_bytes as f64 * 100.0) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_percent_is_zero_when_total_is_zero() {
        let metrics = Metrics {
            cpu_percent: 0.0,
            memory_used_bytes: 0,
            memory_total_bytes: 0,
            uptime_secs: 0,
            temperature_celsius: None,
        };

        assert_eq!(metrics.memory_percent(), 0.0);
    }

    #[test]
    fn memory_percent_check() {
        let metrics = Metrics {
            cpu_percent: 0.0,
            memory_used_bytes: 4,
            memory_total_bytes: 16,
            uptime_secs: 0,
            temperature_celsius: None,
        };

        assert_eq!(metrics.memory_percent(), 25.0);
    }
}
