pub mod auth;
pub mod config;
pub mod error;
pub mod handlers;
pub mod models;
pub mod schemas;

use axum::Router;
use sqlx::PgPool;
use std::sync::Arc;
use tower_http::cors::CorsLayer;

pub struct AppState {
    pub pool: PgPool,
    pub config: config::Config,
}

pub async fn run_migrations(pool: &PgPool) {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS "user" (
            id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
            username VARCHAR(255) UNIQUE NOT NULL,
            password VARCHAR(255) NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await
    .expect("Failed to create user table");

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS task (
            id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
            title VARCHAR(255) NOT NULL,
            description TEXT NOT NULL,
            status VARCHAR(50) NOT NULL DEFAULT 'OPEN',
            user_id UUID NOT NULL REFERENCES "user"(id)
        )
        "#,
    )
    .execute(pool)
    .await
    .expect("Failed to create task table");
}

pub async fn create_app(pool: PgPool, config: config::Config) -> Router {
    let state = Arc::new(AppState {
        pool,
        config,
    });

    Router::new()
        .route("/auth/signup", axum::routing::post(handlers::auth::signup))
        .route("/auth/signin", axum::routing::post(handlers::auth::signin))
        .route("/tasks", axum::routing::get(handlers::tasks::list).post(handlers::tasks::create))
        .route(
            "/tasks/:id",
            axum::routing::get(handlers::tasks::get_by_id).delete(handlers::tasks::delete),
        )
        .route(
            "/tasks/:id/status",
            axum::routing::patch(handlers::tasks::update_status),
        )
        .layer(CorsLayer::permissive())
        .with_state(state)
}
