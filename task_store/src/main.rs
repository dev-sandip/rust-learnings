use axum::{Router, routing::get};
use dotenvy::{dotenv, var};
mod logging;
#[tokio::main]
async fn main() {
    dotenv().ok();
    logging::init();
    let database_url = var("DATABASE_URL").expect("DATABASE_URL must be set");
    let port = var("PORT").unwrap_or_else(|_| "3000".to_string());
    println!("DATABASE_URL: {}", database_url);
    let app = Router::new()
        .route("/", get(|| async { "Hello World" }))
        .layer(logging::http_trace_layer());

    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{}", port))
        .await
        .unwrap();
    tracing::info!("Server listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
