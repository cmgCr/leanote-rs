use axum::{
    extract::{Multipart, Path, Query, State},
    Json,
};
use leanote_core::dto::file::{FileInfoRes, ListImagesReq, AttachInfoRes};

use crate::error::{ApiError, ApiResult, FileResponse};
use crate::extractor::auth_user::AuthUser;
use crate::state::AppState;

pub async fn upload_image(
    State(state): State<AppState>,
    user: AuthUser,
    mut multipart: Multipart,
) -> ApiResult<Json<FileInfoRes>> {
    let mut file_data: Option<(String, String, Vec<u8>)> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| ApiError::Core(leanote_core::AppError::BadRequest(format!("Multipart error: {}", e))))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            let original_name = field
                .file_name()
                .unwrap_or("unknown")
                .to_string();
            let content_type = field
                .content_type()
                .unwrap_or("application/octet-stream")
                .to_string();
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

    let res = state
        .file
        .upload_image(&user.user_id, &original_name, &content_type, &data)
        .await?;

    Ok(Json(res))
}

pub async fn get_image(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> ApiResult<FileResponse> {
    let (data, mime_type, title) = state.file.get_image(&user.user_id, &id).await?;
    Ok(FileResponse {
        data,
        content_type: mime_type,
        filename: title,
        inline: true,
    })
}

pub async fn list_images(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListImagesReq>,
) -> ApiResult<Json<Vec<FileInfoRes>>> {
    let res = state.file.list_images(&user.user_id, query).await?;
    Ok(Json(res))
}

pub async fn delete_image(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> ApiResult<Json<leanote_core::error::ErrorResponse>> {
    state.file.delete_image(&user.user_id, &id).await?;
    Ok(Json(leanote_core::error::ErrorResponse::success("deleted")))
}

pub async fn upload_attach(
    State(state): State<AppState>,
    user: AuthUser,
    mut multipart: Multipart,
) -> ApiResult<Json<AttachInfoRes>> {
    let mut note_id: Option<String> = None;
    let mut file_data: Option<(String, String, Vec<u8>)> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| ApiError::Core(leanote_core::AppError::BadRequest(format!("Multipart error: {}", e))))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "note_id" {
            let text = field
                .text()
                .await
                .map_err(|e| ApiError::Core(leanote_core::AppError::BadRequest(format!("Failed to read note_id: {}", e))))?;
            note_id = Some(text);
        } else if name == "file" {
            let original_name = field
                .file_name()
                .unwrap_or("unknown")
                .to_string();
            let content_type = field
                .content_type()
                .unwrap_or("application/octet-stream")
                .to_string();
            let data = field
                .bytes()
                .await
                .map_err(|e| ApiError::Core(leanote_core::AppError::BadRequest(format!("Failed to read file: {}", e))))?;
            file_data = Some((original_name, content_type, data.to_vec()));
        }
    }

    let nid = note_id.ok_or(ApiError::Core(leanote_core::AppError::BadRequest(
        "note_id is required".into(),
    )))?;
    let (original_name, content_type, data) = file_data
        .ok_or(ApiError::Core(leanote_core::AppError::BadRequest("No file provided".into())))?;

    let res = state
        .attach
        .upload_attach(&user.user_id, &nid, &original_name, &content_type, &data)
        .await?;

    Ok(Json(res))
}

pub async fn list_attachs(
    State(state): State<AppState>,
    user: AuthUser,
    Path(note_id): Path<String>,
) -> ApiResult<Json<Vec<AttachInfoRes>>> {
    let res = state.attach.list_attachs(&user.user_id, &note_id).await?;
    Ok(Json(res))
}

pub async fn download_attach(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> ApiResult<FileResponse> {
    let (data, mime_type, title) = state.attach.download_attach(&user.user_id, &id).await?;
    Ok(FileResponse {
        data,
        content_type: mime_type,
        filename: title,
        inline: false,
    })
}

pub async fn delete_attach(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> ApiResult<Json<leanote_core::error::ErrorResponse>> {
    state.attach.delete_attach(&user.user_id, &id).await?;
    Ok(Json(leanote_core::error::ErrorResponse::success("deleted")))
}