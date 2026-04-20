use axum::{extract::{Path, State}, Json};
use leanote_core::dto::tag::TagRes;
use leanote_core::model::tag::Tag;

use crate::error::ApiError;
use crate::extractor::auth_user::AuthUser;
use crate::state::AppState;

fn tag_to_res(tag: &Tag) -> TagRes {
    TagRes {
        id: tag.id.unwrap().to_hex(),
        name: tag.name.clone(),
        count: tag.count,
        created_at: tag.created_at.to_rfc3339(),
    }
}

pub async fn list(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<TagRes>>, ApiError> {
    let tags = state.tag.list(&user.user_id).await?;
    Ok(Json(tags.iter().map(tag_to_res).collect()))
}

pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<leanote_core::dto::tag::CreateTagReq>,
) -> Result<Json<TagRes>, ApiError> {
    let tag = state.tag.create(&user.user_id, req.name).await?;
    Ok(Json(tag_to_res(&tag)))
}

pub async fn delete(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<leanote_core::error::ErrorResponse>, ApiError> {
    state.tag.delete(&user.user_id, &id).await?;
    Ok(Json(leanote_core::error::ErrorResponse::success("deleted")))
}