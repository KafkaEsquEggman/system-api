use axum::{
    extract::State,
    response::sse::{Event, KeepAlive, Sse},
};
use tokio_stream::{Stream, StreamExt, wrappers::WatchStream};

use crate::http::{dto::MetricsDto, state::AppState};

pub async fn stream_metrics(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, axum::Error>>> {
    let stream = WatchStream::new(state.metrics.subscribe())
        .map(|metrics| Event::default().json_data(MetricsDto::from(metrics))); // Metrics → MetricsDto → Event

    Sse::new(stream).keep_alive(KeepAlive::default())
}
