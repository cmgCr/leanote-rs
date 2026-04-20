use axum::{extract::{Path, Query, State}, Json};
use leanote_core::dto::note::{ContentHistoryEntryRes, CreateNoteReq, ListNotesReq, NoteRes, UpdateNoteReq};

use crate::error::ApiError;
use crate::extractor::auth_user::AuthUser;
use crate::state::AppState;

pub async fn list(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListNotesReq>,
) -> Result<Json<Vec<NoteRes>>, ApiError> {
    let res = state.note.list(&user.user_id, query).await?;
    Ok(Json(res))
}

pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateNoteReq>,
) -> Result<Json<NoteRes>, ApiError> {
    let res = state.note.create(&user.user_id, req).await?;
    Ok(Json(res))
}

pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<NoteRes>, ApiError> {
    let res = state.note.get(&id).await?;
    Ok(Json(res))
}

pub async fn update(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(req): Json<UpdateNoteReq>,
) -> Result<Json<NoteRes>, ApiError> {
    let res = state.note.update(&id, &user.user_id, req).await?;
    Ok(Json(res))
}

pub async fn delete(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<leanote_core::error::ErrorResponse>, ApiError> {
    state.note.delete(&id, &user.user_id).await?;
    Ok(Json(leanote_core::error::ErrorResponse::success("deleted")))
}

pub async fn list_history(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Vec<ContentHistoryEntryRes>>, ApiError> {
    let res = state.note.list_history(&id, &user.user_id).await?;
    Ok(Json(res))
}