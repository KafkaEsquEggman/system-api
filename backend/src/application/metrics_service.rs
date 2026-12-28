use std::time::Duration;

use tokio::sync::watch;

use super::ports::Collector;
use crate::domain::metrics::Metrics;

#[derive(Clone)]
pub struct MetricsService {
    latest: watch::Receiver<Metrics>,
}

impl MetricsService {
    pub fn start(mut collector: Box<dyn Collector>, period: Duration) -> Self {
        let (tx, latest) = watch::channel(collector.collect());

        tokio::spawn(async move {
            loop {
                tokio::time::sleep(period).await;
                if tx.send(collector.collect()).is_err() {
                    break;
                }
            }
        });

        Self { latest }
    }

    pub fn current(&self) -> Metrics {
        self.latest.borrow().clone()
    }

    pub fn subscribe(&self) -> watch::Receiver<Metrics> {
        self.latest.clone()
    }
}
