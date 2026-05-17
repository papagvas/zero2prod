use secrecy::ExposeSecret;

use zero2prod::startup::run;
use zero2prod::configuration::get_config;
use zero2prod::telemetry;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let subscriber = telemetry::get_subscriber("zero2prod", "info", std::io::stdout);
    telemetry::init_subscriber(subscriber);

    let config = get_config().expect("Failed to load config");
    let connections = sqlx::PgPool::connect(config.database.connection_string().expose_secret())
        .await
        .expect("Failed to create a connection pool");
    let listener = tokio::net::TcpListener::bind(format!("{}:{}", config.application.host, config.application.port)).await?;
    run(listener, connections)?.await
}
