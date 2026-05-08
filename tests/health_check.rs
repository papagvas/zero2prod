use zero2prod::spawn_app;

#[tokio::test]
async fn dummy_test() {
    // 1. spawn app
    // 2. send req to app
    // 3. compare results with expected!
    // right?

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
