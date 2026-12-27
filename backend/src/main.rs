use std::time::Duration;

use backend::{
    application::metrics_service::MetricsService,
    http::{router, state::AppState},
    infrastructure::demo_collector::DemoCollector,
};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let collector = Box::new(DemoCollector::default());
    let metrics = MetricsService::start(collector, Duration::from_secs(1));
    let app = router::build(AppState { metrics });

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    axum::serve(listener, app).await
}