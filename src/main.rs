use zero2prod::startup::run;
use zero2prod::configuration::get_config;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let config = get_config().expect("Failed to load config");
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", config.application_port)).await?;
    run(listener)?.await
}
