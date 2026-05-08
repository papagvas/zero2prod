use tokio::net::TcpListener;
use axum::{
    http::StatusCode,
    serve::Serve,
    routing::get,
    Router,
};

async fn health_check() -> StatusCode {
    StatusCode::OK
}

pub async fn spawn_app() -> Result<u16, std::io::Error> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let server = run(listener)?;
    let port = server.local_addr()?.port();
    let _ = tokio::spawn(async move { server.await });
    Ok(port)
}

pub fn run(listener: TcpListener) -> Result<Serve<TcpListener, Router<()>, Router<()>>, std::io::Error> {
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/health_check", get(health_check));

    Ok(axum::serve(listener, app))
}
