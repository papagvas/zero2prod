use zero2prod::startup::run;
use zero2prod::configuration::get_config;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let config = get_config().expect("Failed to load config");
    let connections = sqlx::PgPool::connect(&config.database.connection_string())
        .await
        .expect("Failed to create a connection pool");
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", config.application_port)).await?;
    run(listener, connections)?.await
}
