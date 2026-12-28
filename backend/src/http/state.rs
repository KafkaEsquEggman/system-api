use crate::application::metrics_service::MetricsService;

#[derive(Clone)]
pub struct AppState {
    pub metrics: MetricsService,
    pub demo: bool,
}
