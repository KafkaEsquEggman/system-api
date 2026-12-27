use std::time::Duration;

use backend::{
    application::{metrics_service::MetricsService, ports::Collector},
    http::{router, state::AppState},
    infrastructure::{demo_collector::DemoCollector, system_collector::SystemCollector},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let demo = std::env::args().any(|arg| arg == "--demo");

    let collector: Box<dyn Collector> = if demo {
        Box::new(DemoCollector::default())
    } else {
        Box::new(SystemCollector::new()?)
    };

    let metrics = MetricsService::start(collector, Duration::from_secs(1));
    let app = router::build(AppState { metrics });

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
