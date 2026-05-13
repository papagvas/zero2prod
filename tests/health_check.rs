use sqlx::{Connection, Executor, PgConnection, PgPool};
use uuid::Uuid;

use zero2prod::startup::run;
use zero2prod::configuration::{DatabaseSettings, get_config};

pub struct TestApp {
    pub address: String,
    pub connections: PgPool,
}

async fn spawn_app(endpoint: &str) -> Result<TestApp, std::io::Error> {
    let mut config = get_config().expect("Failed to load config");
    config.database.database_name = Uuid::new_v4().to_string();
    let connections = configure_database(&config.database).await;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let server = run(listener, connections.clone())?;
    let address = format!("http://127.0.0.1:{}/{}", server.local_addr()?.port(), endpoint);
    tokio::spawn(async move { server.await });
    Ok(TestApp { address, connections } )
}

pub async fn configure_database(config: &DatabaseSettings) -> PgPool {
    let mut connection = PgConnection::connect(&config.connection_string_without_db())
        .await
        .expect("Failed to connect to Postgres");
    
    connection
        .execute(format!(r#"CREATE DATABASE "{}";"#, config.database_name).as_str())
        .await
        .expect("Failed to create database.");

    let connection_pool = PgPool::connect(&config.connection_string())
        .await
        .expect("Failed to connect to Postgres.");
    sqlx::migrate!("./migrations")
        .run(&connection_pool)
        .await
        .expect("Failed to migrate the database");

    connection_pool
}

#[tokio::test]
async fn health_check_works() {
    let test_app = spawn_app("health_check").await.expect("Failed to spawn app");
    let client = reqwest::Client::new();

    let response = client
        .get(&test_app.address)
        .send()
        .await
        .expect("Failed to send a request");
    
    assert!(response.status().is_success());
    assert_eq!(Some(0), response.content_length());
    
}

#[tokio::test]
async fn subscribe_returns_200_when_valid() {
    let test_app = spawn_app("subscribe").await.expect("Failed to spawn an app");
    let client = reqwest::Client::new();

    let body = "name=le%20guin&email=ursula_le_guin%40gmail.com";
    let response = client
        .post(&test_app.address)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("Failed to execute the request");
    
    let saved = sqlx::query!("SELECT email, name FROM subscriptions",)
        .fetch_one(&test_app.connections)
        .await
        .expect("Failed to fetch saved subscription");

    assert_eq!("ursula_le_guin@gmail.com", saved.email);
    assert_eq!("le guin", saved.name);
    assert_eq!(200_u16, response.status().as_u16()); 
}

#[tokio::test]
async fn subscribe_returns_400_when_invalid() {
    let test_app = spawn_app("subscribe").await.expect("Failed to spawn an app");
    let client = reqwest::Client::new();
    let test_cases = [
        ("name=le%20guin", "missing the email"),
        ("email=ursula_le_guin%40gmail.com", "missing the name"),
        ("", "missing both name and email")
    ];

    for (body, err_msg) in test_cases {
        let response = client
            .post(&test_app.address)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .await
            .expect("Failed to execute the request");

        assert_eq!(422, response.status().as_u16(), "The API did not fail when the body was {}", err_msg);
    }
}
