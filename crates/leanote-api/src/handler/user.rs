use axum::{extract::State, Json};
use leanote_core::dto::user::{UpdateUserReq, UserRes};

use crate::error::ApiError;
use crate::extractor::auth_user::AuthUser;
use crate::state::AppState;

pub async fn get_me(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<UserRes>, ApiError> {
    let res = state.user.get_user(&user.user_id).await?;
    Ok(Json(res))
}

pub async fn update_me(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<UpdateUserReq>,
) -> Result<Json<UserRes>, ApiError> {
    let res = state.user.update_user(&user.user_id, req).await?;
    Ok(Json(res))
}