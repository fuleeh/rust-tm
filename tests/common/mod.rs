use std::net::SocketAddr;

use rust_tm::{config, create_app, run_migrations};
use sqlx::PgPool;

pub async fn setup() -> (String, PgPool) {
    let stage = std::env::var("STAGE").unwrap_or_else(|_| "test".into());
    let env_file = if stage == "prod" {
        format!(".env.{}", stage)
    } else {
        format!(".env.stage.{}", stage)
    };
    dotenvy::from_filename(&env_file).ok();

    let config = config::Config::from_env();
    let pool = PgPool::connect(&config.database_url)
        .await
        .expect("Failed to connect to test database");

    run_migrations(&pool).await;

    let app = create_app(pool.clone(), config).await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("Failed to bind");
    let addr = listener.local_addr().unwrap();

    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    (format!("http://{}", addr), pool)
}

pub async fn clean_db(pool: &PgPool) {
    sqlx::query("DELETE FROM task")
        .execute(pool)
        .await
        .ok();
    sqlx::query(r#"DELETE FROM "user""#)
        .execute(pool)
        .await
        .ok();
}
