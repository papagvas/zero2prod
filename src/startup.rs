use tokio::net::TcpListener;
use axum::{
    serve::Serve,
    routing::{get, post},
    Router,
};
use sqlx::PgPool;

use crate::routes;

pub fn run(listener: TcpListener, connections: PgPool) -> Result<Serve<TcpListener, Router<()>, Router<()>>, std::io::Error> {
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/health_check", get(routes::health_check))
        .route("/subscribe", post(routes::subscribe))
        .with_state(connections);

    Ok(axum::serve(listener, app))
}
