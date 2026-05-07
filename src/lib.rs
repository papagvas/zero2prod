use tokio::net::TcpListener;
use axum::{
    extract::Form,
    http::StatusCode,
    serve::Serve,
    routing::{get, post},
    Router,
};

#[derive(serde::Deserialize)]
struct FormData {
    email: String,
    name: String
}

async fn subscribe(Form(_user_data): Form<FormData>) -> StatusCode {
    StatusCode::OK
}

async fn health_check() -> StatusCode {
    StatusCode::OK
}

pub fn run(listener: TcpListener) -> Result<Serve<TcpListener, Router<()>, Router<()>>, std::io::Error> {
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/health_check", get(health_check))
        .route("/subscribe", post(subscribe));

    Ok(axum::serve(listener, app))
}
