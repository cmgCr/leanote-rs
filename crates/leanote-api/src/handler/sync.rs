use axum::{extract::{Query, State}, Json};
use leanote_core::dto::sync::{SyncReq, SyncRes};
use crate::error::ApiError;
use crate::extractor::auth_user::AuthUser;
use crate::state::AppState;

pub async fn sync(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<SyncReq>,
) -> Result<Json<SyncRes>, ApiError> {
    let after_usn = query.after_usn.unwrap_or(0);
    let res = state.sync.sync(&user.user_id, after_usn, query.limit).await?;
    Ok(Json(res))
}

pub async fn get_usn(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<serde_json::Value>, ApiError> {
    let usn = state.sync.get_usn(&user.user_id).await?;
    Ok(Json(serde_json::json!({ "last_usn": usn })))
}