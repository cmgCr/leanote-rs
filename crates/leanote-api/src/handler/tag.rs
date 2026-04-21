use axum::{extract::{Path, State}, Json};
use leanote_core::dto::tag::TagRes;

use crate::error::ApiError;
use crate::extractor::auth_user::AuthUser;
use crate::state::AppState;

pub async fn list(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<TagRes>>, ApiError> {
    let res = state.tag.list(&user.user_id).await?;
    Ok(Json(res))
}

pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<leanote_core::dto::tag::CreateTagReq>,
) -> Result<Json<TagRes>, ApiError> {
    let res = state.tag.create(&user.user_id, req.name).await?;
    Ok(Json(res))
}

pub async fn delete(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<leanote_core::error::ErrorResponse>, ApiError> {
    state.tag.delete(&user.user_id, &id).await?;
    Ok(Json(leanote_core::error::ErrorResponse::success("deleted")))
}