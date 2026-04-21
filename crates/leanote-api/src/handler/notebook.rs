use axum::{extract::{Path, State}, Json};
use leanote_core::dto::notebook::{CreateNotebookReq, NotebookRes, UpdateNotebookReq};

use crate::error::ApiError;
use crate::extractor::auth_user::AuthUser;
use crate::state::AppState;

pub async fn list(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<NotebookRes>>, ApiError> {
    let res = state.notebook.list(&user.user_id).await?;
    Ok(Json(res))
}

pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateNotebookReq>,
) -> Result<Json<NotebookRes>, ApiError> {
    let res = state.notebook.create(&user.user_id, req).await?;
    Ok(Json(res))
}

pub async fn update(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(req): Json<UpdateNotebookReq>,
) -> Result<Json<NotebookRes>, ApiError> {
    let res = state.notebook.update(&user.user_id, &id, req).await?;
    Ok(Json(res))
}

pub async fn delete(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<leanote_core::error::ErrorResponse>, ApiError> {
    state.notebook.delete(&user.user_id, &id).await?;
    Ok(Json(leanote_core::error::ErrorResponse::success("deleted")))
}