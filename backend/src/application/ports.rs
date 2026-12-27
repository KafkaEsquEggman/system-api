use crate::domain::metrics::Metrics;

pub trait Collector: Send {
    fn collect(&mut self) -> Metrics;
}
