use zero2prod::startup::run;

async fn spawn_app() -> Result<u16, std::io::Error> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let server = run(listener)?;
    let port = server.local_addr()?.port();
    tokio::spawn(async move { server.await });
    Ok(port)
}

#[tokio::test]
async fn health_check_works() {
    let port = spawn_app().await.expect("Failed to spawn app");
    let client = reqwest::Client::new();

    let response = client
        .get(format!("http://127.0.0.1:{}/health_check", &port))
        .send()
        .await
        .expect("Failed to send a request");
    
    assert!(response.status().is_success());
    assert_eq!(Some(0), response.content_length());
    
}

#[tokio::test]
async fn subscribe_returns_200_when_valid() {
    let port = spawn_app().await.expect("Failed to spawn an app");
    let client = reqwest::Client::new();

    let body = "name=le%20guin&email=ursula_le_guin%40gmail.com";
    let response = client
        .post(format!("http://127.0.0.1:{}/subscribe", &port))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("Failed to execute the request");

    assert_eq!(200_u16, response.status().as_u16()); 
}

#[tokio::test]
async fn subscribe_returns_400_when_invalid() {
    let port = spawn_app().await.expect("Failed to spawn an app");
    let client = reqwest::Client::new();
    let test_cases = [
        ("name=le%20guin", "missing the email"),
        ("email=ursula_le_guin%40gmail.com", "missing the name"),
        ("", "missing both name and email")
    ];

    for (body, err_msg) in test_cases {
        let response = client
            .post(format!("http://127.0.0.1:{}/subscribe", &port))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .await
            .expect("Failed to execute the request");

        assert_eq!(422, response.status().as_u16(), "The API did not fail when the body was {}", err_msg);
    }
}
