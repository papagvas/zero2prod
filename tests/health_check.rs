use secrecy::ExposeSecret;
use std::sync::LazyLock;
use sqlx::{raw_sql, Connection, PgConnection, PgPool, AssertSqlSafe};
use uuid::Uuid;

use zero2prod::startup::run;
use zero2prod::configuration::{DatabaseSettings, get_config};
use zero2prod::telemetry;

pub struct TestApp {
    pub address: String,
    pub connections: PgPool,
}

static TRACING: LazyLock<()> = LazyLock::new( || {
    if std::env::var("TEST_LOG").is_ok() {  
        let subscriber = telemetry::get_subscriber("test", "info", std::io::stdout);
        telemetry::init_subscriber(subscriber);
    } else {
        let subscriber = telemetry::get_subscriber("test", "info", std::io::sink);
        telemetry::init_subscriber(subscriber);
    }
});

async fn spawn_app(endpoint: &str) -> Result<TestApp, std::io::Error> {
    LazyLock::force(&TRACING);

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
    let mut connection = PgConnection::connect(config.connection_string_without_db().expose_secret())
        .await
        .expect("Failed to connect to Postgres");
    
    raw_sql(AssertSqlSafe(format!(r#"CREATE DATABASE "{}";"#, config.database_name)))
        .execute(&mut connection)
        .await
        .expect("Failed to create database.");

    let connection_pool = PgPool::connect(config.connection_string().expose_secret())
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
async fn subscribe_returns_422_when_invalid() {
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
