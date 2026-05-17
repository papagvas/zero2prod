use tower::ServiceBuilder;
use tower_http::{
    ServiceBuilderExt, 
    request_id::MakeRequestUuid,
    trace::{TraceLayer, DefaultOnResponse},
};
use tokio::net::TcpListener;
use tracing::Level;
use axum::{
    serve::Serve,
    routing::{get, post},
    Router,
};
use sqlx::PgPool;

use crate::routes;

pub fn run(listener: TcpListener, connections: PgPool) -> Result<Serve<TcpListener, Router<()>, Router<()>>, std::io::Error> {
    let tracing_service = ServiceBuilder::new()
        .set_x_request_id(MakeRequestUuid)
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|req: &axum::http::Request<_>| {
                    tracing::info_span!(
                        "HTTP Request",
                        request_id = % match req.headers().get("x-request-id") {
                            None => "missing",
                            Some(h) => h.to_str().unwrap_or("invalid"),
                        },
                        http_method = %req.method().as_str(),
                        uri = %req.uri(),
                    )
                })
                .on_response(DefaultOnResponse::new().level(Level::INFO)))
        .propagate_x_request_id();

    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/health_check", get(routes::health_check))
        .route("/subscribe", post(routes::subscribe))
        .with_state(connections)
        .layer(tracing_service);

    Ok(axum::serve(listener, app))
}
