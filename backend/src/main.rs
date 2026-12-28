use clap::Parser;
use std::time::Duration;

use backend::{
    application::{metrics_service::MetricsService, ports::Collector},
    config::Config,
    http::{router, state::AppState},
    infrastructure::{demo_collector::DemoCollector, system_collector::SystemCollector},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::parse();

    let collector: Box<dyn Collector> = if config.demo {
        Box::new(DemoCollector::default())
    } else {
        Box::new(SystemCollector::new()?)
    };

    let metrics = MetricsService::start(collector, Duration::from_secs(1));
    let app = router::build(
        AppState {
            metrics,
            demo: config.demo,
        },
        &config.static_dir,
    );

    let listener = tokio::net::TcpListener::bind(config.addr).await?;
    println!("Talaia listening on http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;

    Ok(())
}
