use axum::{extract::{Path, Query, State}, Json};
use leanote_core::dto::blog::{BlogPostRes, CommentRes, CreateCommentReq, LikeRes, ListBlogReq};
use leanote_core::dto::share::{SharedNoteRes, ShareNoteReq, ShareInfoRes};
use leanote_core::error::ErrorResponse;

use crate::error::ApiError;
use crate::extractor::auth_user::AuthUser;
use crate::state::AppState;

pub async fn list_blog_posts(
    Path(user_id): Path<String>,
    Query(query): Query<ListBlogReq>,
    State(state): State<AppState>,
) -> Result<Json<Vec<BlogPostRes>>, ApiError> {
    let res = state.blog.list_blog_posts(&user_id, query).await?;
    Ok(Json(res))
}

pub async fn get_blog_post(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<BlogPostRes>, ApiError> {
    let res = state.blog.get_blog_post(&id).await?;
    Ok(Json(res))
}

pub async fn toggle_like(
    Path(id): Path<String>,
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<LikeRes>, ApiError> {
    let res = state.blog.toggle_like(&id, &user.user_id).await?;
    Ok(Json(res))
}

pub async fn add_comment(
    Path(id): Path<String>,
    user: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<CreateCommentReq>,
) -> Result<Json<CommentRes>, ApiError> {
    let res = state.blog.add_comment(&id, &user.user_id, req).await?;
    Ok(Json(res))
}

pub async fn list_comments(
    Path(id): Path<String>,
    State(state): State<AppState>,
    Query(query): Query<ListCommentsQuery>,
) -> Result<Json<Vec<CommentRes>>, ApiError> {
    let res = state.blog.list_comments(&id, query.page, query.limit).await?;
    Ok(Json(res))
}

pub async fn delete_comment(
    Path(id): Path<String>,
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<ErrorResponse>, ApiError> {
    state.blog.delete_comment(&id, &user.user_id).await?;
    Ok(Json(ErrorResponse::success("deleted")))
}

pub async fn share_note(
    user: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<ShareNoteReq>,
) -> Result<Json<ShareInfoRes>, ApiError> {
    let res = state.share.share_note(&user.user_id, req).await?;
    Ok(Json(res))
}

pub async fn list_shared_notes(
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<SharedNoteRes>>, ApiError> {
    let res = state.share.list_shared_notes(&user.user_id).await?;
    Ok(Json(res))
}

pub async fn get_shared_note(
    Path(id): Path<String>,
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<leanote_core::dto::note::NoteRes>, ApiError> {
    let res = state.share.get_shared_note(&id, &user.user_id).await?;
    Ok(Json(res))
}

pub async fn delete_share(
    Path(id): Path<String>,
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<ErrorResponse>, ApiError> {
    state.share.delete_share(&id, &user.user_id).await?;
    Ok(Json(ErrorResponse::success("deleted")))
}

#[derive(Debug, serde::Deserialize)]
pub struct ListCommentsQuery {
    pub page: Option<u32>,
    pub limit: Option<u32>,
}