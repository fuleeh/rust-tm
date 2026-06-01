use std::net::SocketAddr;

use rust_tm::{config, create_app, run_migrations};

fn load_env() {
    let stage = std::env::var("STAGE").unwrap_or_else(|_| "dev".into());
    let env_file = if stage == "prod" {
        format!(".env.{}", stage)
    } else {
        format!(".env.stage.{}", stage)
    };
    dotenvy::from_filename(&env_file).ok();
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    load_env();

    let config = config::Config::from_env();

    let pool = sqlx::PgPool::connect(&config.database_url)
        .await
        .expect("Failed to connect to database");

    run_migrations(&pool).await;

    let app = create_app(pool, config).await;

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind");

    axum::serve(listener, app)
        .await
        .expect("Server error");
}
