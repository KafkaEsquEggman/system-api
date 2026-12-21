use std::sync::{Arc, Mutex};

use axum::{extract::State, routing::get, response::Json, Router,};
use serde_json::{json, Value};
use sysinfo::System;

type SharedSystem = Arc<Mutex<System>>;

#[tokio::main]
async fn main() {
    // build our application with a single route
    let sys: SharedSystem = Arc::new(Mutex::new(System::new_all().expect("REASON")));
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/memory", get(get_memory))
        .with_state(sys);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn get_memory(State(sys): State<SharedSystem>) -> Json<Value>{
    let mut sys = sys.lock().unwrap();
    sys.refresh_memory();

    Json(json!({ 
        "total": sys.total_memory(), 
        "used": sys.used_memory(),
        "total_swap": sys.total_swap(),
        "used_swap": sys.used_swap()
    }))
}