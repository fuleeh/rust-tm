use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use std::sync::Arc;

use crate::auth;
use crate::error::AppError;
use crate::models::User;
use crate::schemas::{AuthCredentials, TokenResponse};
use crate::AppState;

pub async fn signup(
    State(state): State<Arc<AppState>>,
    Json(dto): Json<AuthCredentials>,
) -> Result<(StatusCode, Json<()>), AppError> {
    dto.validate().map_err(AppError::Validation)?;

    if User::find_by_username(&state.pool, &dto.username)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict("Username already exists".into()));
    }

    let hashed = bcrypt::hash(&dto.password, bcrypt::DEFAULT_COST)
        .map_err(|e| {
            tracing::error!("bcrypt error: {:?}", e);
            AppError::Internal("Failed to hash password".into())
        })?;

    User::create(&state.pool, &dto.username, &hashed).await?;

    Ok((StatusCode::CREATED, Json(())))
}

pub async fn signin(
    State(state): State<Arc<AppState>>,
    Json(dto): Json<AuthCredentials>,
) -> Result<(StatusCode, Json<TokenResponse>), AppError> {
    dto.validate().map_err(AppError::Validation)?;

    let user = User::find_by_username(&state.pool, &dto.username)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid credentials".into()))?;

    let valid = bcrypt::verify(&dto.password, &user.password)
        .map_err(|e| {
            tracing::error!("bcrypt verify error: {:?}", e);
            AppError::Internal("Authentication error".into())
        })?;

    if !valid {
        return Err(AppError::Unauthorized("Invalid credentials".into()));
    }

    let access_token = auth::create_token(user.id, &user.username, &state.config)?;

    Ok((StatusCode::CREATED, Json(TokenResponse { access_token })))
}
