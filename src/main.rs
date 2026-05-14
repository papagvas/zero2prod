use tracing::subscriber::set_global_default;
use tracing_subscriber::{
    layer::SubscriberExt,
    EnvFilter,
    Registry,
};
use tracing_bunyan_formatter::{BunyanFormattingLayer, JsonStorageLayer};

use zero2prod::startup::run;
use zero2prod::configuration::get_config;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));
    let formatting_layer = BunyanFormattingLayer::new(
        "zero2prod".into(),
        std::io::stdout,
    );
    let subscriber = Registry::default()
        .with(env_filter)
        .with(JsonStorageLayer)
        .with(formatting_layer);
    set_global_default(subscriber).expect("Failed to set subscriber");

    let config = get_config().expect("Failed to load config");
    let connections = sqlx::PgPool::connect(&config.database.connection_string())
        .await
        .expect("Failed to create a connection pool");
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", config.application_port)).await?;
    run(listener, connections)?.await
}
