use axum::{extract::State, Json};
use leanote_core::dto::auth::{LoginReq, LoginRes, RegisterReq};
use leanote_core::error::ErrorResponse;

use crate::error::ApiError;
use crate::state::AppState;

pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterReq>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let user = state.auth.register(req).await?;
    Ok(Json(serde_json::json!({
        "ok": true,
        "id": user.id.unwrap().to_hex(),
        "username": user.username,
        "email": user.email,
    })))
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginReq>,
) -> Result<Json<LoginRes>, ApiError> {
    let res = state.auth.login(req).await?;
    Ok(Json(res))
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(body): Json<leanote_core::dto::auth::RefreshReq>,
) -> Result<Json<LoginRes>, ApiError> {
    let claims = state
        .auth
        .validate_token(&body.refresh_token)
        .map_err(|e| ApiError::Core(e))?;

    use jsonwebtoken::{encode, EncodingKey, Header};
    let now = chrono::Utc::now().timestamp();
    let access_ttl = state.auth.access_token_ttl();
    let new_claims = leanote_service::auth::Claims {
        sub: claims.sub,
        role: claims.role,
        exp: now + access_ttl,
        iat: now,
    };

    let access_token = encode(
        &Header::default(),
        &new_claims,
        &EncodingKey::from_secret(state.auth.jwt_secret().as_bytes()),
    )
    .map_err(|e| ApiError::Core(leanote_core::AppError::Internal(e.to_string())))?;

    Ok(Json(LoginRes {
        access_token,
        refresh_token: body.refresh_token,
        expires_in: access_ttl,
    }))
}

pub async fn logout() -> Result<Json<ErrorResponse>, ApiError> {
    Ok(Json(ErrorResponse::new("logged out")))
}