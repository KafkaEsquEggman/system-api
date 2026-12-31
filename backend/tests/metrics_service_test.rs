use std::time::Duration;

use backend::{
    application::{metrics_service::MetricsService, ports::Collector},
    domain::metrics::Metrics,
};

/// Returns 1.0, 2.0, 3.0... as CPU usage, one step per reading.
struct FakeCollector {
    calls: u32,
}

impl Collector for FakeCollector {
    fn collect(&mut self) -> Metrics {
        self.calls += 1;

        Metrics {
            cpu_percent: self.calls as f32,
            memory_used_bytes: 0,
            memory_total_bytes: 0,
            uptime_secs: 0,
            temperature_celsius: None,
            disks: Vec::new(),
            network: None,
        }
    }
}

fn start_service() -> MetricsService {
    let collector = Box::new(FakeCollector { calls: 0 });
    MetricsService::start(collector, Duration::from_secs(1))
}

#[tokio::test(start_paused = true)]
async fn has_a_value_as_soon_as_it_starts() {
    let service = start_service();

    assert_eq!(service.current().cpu_percent, 1.0);
}

#[tokio::test(start_paused = true)]
async fn publishes_a_new_value_each_period() {
    let service = start_service();
    let mut rx = service.subscribe();

    rx.changed().await.unwrap();
    assert_eq!(rx.borrow().cpu_percent, 2.0);

    rx.changed().await.unwrap();
    assert_eq!(rx.borrow().cpu_percent, 3.0);
}

#[tokio::test(start_paused = true)]
async fn all_subscribers_share_the_same_reading() {
    let service = start_service();
    let mut first = service.subscribe();
    let mut second = service.subscribe();

    first.changed().await.unwrap();
    second.changed().await.unwrap();

    assert_eq!(first.borrow().cpu_percent, 2.0);
    assert_eq!(second.borrow().cpu_percent, 2.0);
}
