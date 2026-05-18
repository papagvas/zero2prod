use sqlx::postgres::PgPoolOptions;

use zero2prod::startup::run;
use zero2prod::configuration::get_config;
use zero2prod::telemetry;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let subscriber = telemetry::get_subscriber("zero2prod", "info", std::io::stdout);
    telemetry::init_subscriber(subscriber);

    let config = get_config().expect("Failed to load config");
    let connections = PgPoolOptions::new()
        .connect_lazy_with(config.database.with_db());
    let listener = tokio::net::TcpListener::bind(format!("{}:{}", config.application.host, config.application.port)).await?;
    run(listener, connections)?.await
}
