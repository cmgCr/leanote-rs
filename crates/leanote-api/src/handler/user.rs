use axum::{
    extract::{Multipart, State},
    Json,
};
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

pub async fn upload_avatar(
    State(state): State<AppState>,
    user: AuthUser,
    mut multipart: Multipart,
) -> Result<Json<UserRes>, ApiError> {
    let mut file_data: Option<(String, String, Vec<u8>)> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| ApiError::Core(leanote_core::AppError::BadRequest(format!("Multipart error: {}", e))))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            let original_name = field.file_name().unwrap_or("avatar").to_string();
            let content_type = field.content_type().unwrap_or("image/png").to_string();
            let data = field
                .bytes()
                .await
                .map_err(|e| ApiError::Core(leanote_core::AppError::BadRequest(format!("Failed to read file: {}", e))))?;
            file_data = Some((original_name, content_type, data.to_vec()));
            break;
        }
    }

    let (original_name, content_type, data) = file_data
        .ok_or(ApiError::Core(leanote_core::AppError::BadRequest("No file provided".into())))?;

    let file_info = state
        .file
        .upload_image(&user.user_id, &original_name, &content_type, &data)
        .await?;

    let res = state.user.update_avatar(&user.user_id, &format!("/api/v1/files/image/{}", file_info.id)).await?;
    Ok(Json(res))
}