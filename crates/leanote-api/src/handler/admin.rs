use axum::{
    extract::{Path, Query, State},
    Json,
};
use leanote_core::dto::user::{AdminUpdateUserReq, AdminUserRes, ListUsersReq};
use leanote_core::error::ErrorResponse;

use crate::error::ApiError;
use crate::extractor::auth_user::AuthUser;
use crate::state::AppState;

#[derive(Debug, serde::Serialize)]
pub struct ListUsersResponse {
    pub users: Vec<AdminUserRes>,
    pub total: u64,
    pub page: u32,
    pub limit: u32,
}

pub async fn list_users(
    State(state): State<AppState>,
    _user: AuthUser,
    Query(query): Query<ListUsersReq>,
) -> Result<Json<ListUsersResponse>, ApiError> {
    let page = query.page.unwrap_or(1);
    let limit = query.limit.unwrap_or(20);
    let (users, total) = state.admin.list_users(page, limit).await?;
    Ok(Json(ListUsersResponse { users, total, page, limit }))
}

pub async fn get_user(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<AdminUserRes>, ApiError> {
    let res = state.admin.get_user(&id).await?;
    Ok(Json(res))
}

pub async fn update_user(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<String>,
    Json(req): Json<AdminUpdateUserReq>,
) -> Result<Json<AdminUserRes>, ApiError> {
    let res = state.admin.update_user(&id, req).await?;
    Ok(Json(res))
}

pub async fn delete_user(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<ErrorResponse>, ApiError> {
    state.admin.delete_user(&id).await?;
    Ok(Json(ErrorResponse::success("deleted")))
}