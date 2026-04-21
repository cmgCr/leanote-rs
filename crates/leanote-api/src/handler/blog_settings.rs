use axum::{extract::State, Json};
use leanote_core::dto::user_blog::{BlogSettingsRes, UpdateBlogSettingsReq};

use crate::error::ApiError;
use crate::extractor::auth_user::AuthUser;
use crate::state::AppState;

pub async fn get_settings(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<BlogSettingsRes>, ApiError> {
    let res = state.blog_settings.get_settings(&user.user_id).await?;
    Ok(Json(res))
}

pub async fn update_settings(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<UpdateBlogSettingsReq>,
) -> Result<Json<BlogSettingsRes>, ApiError> {
    let res = state.blog_settings.update_settings(&user.user_id, req).await?;
    Ok(Json(res))
}