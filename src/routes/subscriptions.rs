use axum::{
    extract::{Form, State},
    http::StatusCode,
};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, serde::Deserialize)]
pub struct FormData {
    email: String,
    name: String
}

#[tracing::instrument(
    name = "Adding a new subscriber",
    skip(connections, user_data),
    fields(
        request_id = %Uuid::new_v4(),
        subscriber_email = %user_data.email,
        subscriber_name = %user_data.name,
    ))
]
pub async fn subscribe(State(connections): State<PgPool>, Form(user_data): Form<FormData>) -> StatusCode {
    match insert_subscriber(&connections, &user_data).await {
        Ok(_) => {
            StatusCode::OK
        },
        Err(e) => {
            tracing::error!(
                "Failed to execute query: {:?}",
                e,
            );
            StatusCode::INTERNAL_SERVER_ERROR
        },
    }
}

#[tracing::instrument(
    name = "Saving subscriber data in the db",
    skip(connections, user_data),)
]
async fn insert_subscriber(connections: &PgPool, user_data: &FormData) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
            INSERT INTO subscriptions (id, email, name, subscribed_at)
            VALUES ($1, $2, $3, $4)
        "#,
        Uuid::new_v4(),
        user_data.email,
        user_data.name,
        Utc::now()
    )
        .execute(connections)
        .await
        .map_err(|e| {
            tracing::error!("Failed to execute query: {:?}", e);
            e
        })?;
    Ok(())
}
