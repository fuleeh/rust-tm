use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::http::HeaderMap;
use axum::Json;
use std::sync::Arc;
use uuid::Uuid;

use crate::auth;
use crate::error::AppError;
use crate::models::Task;
use crate::schemas::{CreateTask, TaskFilter, TaskResponse, UpdateTaskStatus};
use crate::AppState;

fn validate_status(s: &str) -> bool {
    matches!(s, "OPEN" | "IN_PROGRESS" | "DONE")
}

pub async fn list(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(filter): Query<TaskFilter>,
) -> Result<Json<Vec<TaskResponse>>, AppError> {
    let (user_id, _) = auth::extract_user_from_headers(&headers, &state.config)?;

    let status = filter.status.as_deref();
    let search = filter.search.as_deref();

    let tasks = Task::list_for_user(&state.pool, user_id, status, search).await?;
    let resp: Vec<TaskResponse> = tasks.into_iter().map(Into::into).collect();
    Ok(Json(resp))
}

pub async fn get_by_id(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<TaskResponse>, AppError> {
    let (user_id, _) = auth::extract_user_from_headers(&headers, &state.config)?;

    let task = Task::find_by_id_and_user(&state.pool, id, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Task with ID \"{}\" not found", id)))?;

    Ok(Json(task.into()))
}

pub async fn create(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(dto): Json<CreateTask>,
) -> Result<(StatusCode, Json<TaskResponse>), AppError> {
    let (user_id, _) = auth::extract_user_from_headers(&headers, &state.config)?;

    let task = Task::create(&state.pool, &dto.title, &dto.description, user_id).await?;
    Ok((StatusCode::CREATED, Json(task.into())))
}

pub async fn update_status(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(dto): Json<UpdateTaskStatus>,
) -> Result<Json<TaskResponse>, AppError> {
    if !validate_status(&dto.status) {
        return Err(AppError::Validation(format!(
            "Invalid status: {}. Must be one of OPEN, IN_PROGRESS, DONE",
            dto.status
        )));
    }

    let (user_id, _) = auth::extract_user_from_headers(&headers, &state.config)?;

    let task = Task::update_status(&state.pool, id, user_id, &dto.status)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Task with ID \"{}\" not found", id)))?;

    Ok(Json(task.into()))
}

pub async fn delete(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<(), AppError> {
    let (user_id, _) = auth::extract_user_from_headers(&headers, &state.config)?;

    let affected = Task::delete(&state.pool, id, user_id).await?;

    if affected == 0 {
        return Err(AppError::NotFound(format!(
            "Task with ID \"{}\" not found",
            id
        )));
    }

    Ok(())
}
