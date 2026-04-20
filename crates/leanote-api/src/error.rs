use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::Json;
use leanote_core::error::ErrorResponse;

#[derive(Debug)]
pub enum ApiError {
    Core(leanote_core::AppError),
    Db(mongodb::error::Error),
}

impl From<leanote_core::AppError> for ApiError {
    fn from(e: leanote_core::AppError) -> Self {
        ApiError::Core(e)
    }
}

impl From<mongodb::error::Error> for ApiError {
    fn from(e: mongodb::error::Error) -> Self {
        ApiError::Db(e)
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiError::Core(e) => write!(f, "{}", e),
            ApiError::Db(e) => write!(f, "Database error: {}", e),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, msg) = match &self {
            ApiError::Core(e) => match e {
                leanote_core::AppError::NotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
                leanote_core::AppError::Unauthorized(_) => (StatusCode::UNAUTHORIZED, e.to_string()),
                leanote_core::AppError::Forbidden(_) => (StatusCode::FORBIDDEN, e.to_string()),
                leanote_core::AppError::BadRequest(_) => (StatusCode::BAD_REQUEST, e.to_string()),
                leanote_core::AppError::Conflict(_) => (StatusCode::CONFLICT, e.to_string()),
                leanote_core::AppError::PayloadTooLarge(_) => (StatusCode::PAYLOAD_TOO_LARGE, e.to_string()),
                leanote_core::AppError::UnsupportedMediaType(_) => (StatusCode::UNSUPPORTED_MEDIA_TYPE, e.to_string()),
                leanote_core::AppError::Internal(_) => {
                    (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
                }
            },
            ApiError::Db(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database error".into()),
        };
        (status, Json(ErrorResponse::new(msg))).into_response()
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

pub struct FileResponse {
    pub data: Vec<u8>,
    pub content_type: String,
    pub filename: String,
    pub inline: bool,
}

impl IntoResponse for FileResponse {
    fn into_response(self) -> Response {
        let disposition = if self.inline {
            header::HeaderValue::from_str(&format!("inline; filename=\"{}\"", self.filename)).unwrap_or_else(|_| header::HeaderValue::from_static("inline"))
        } else {
            header::HeaderValue::from_str(&format!("attachment; filename=\"{}\"", self.filename)).unwrap_or_else(|_| header::HeaderValue::from_static("attachment"))
        };

        let content_type = header::HeaderValue::from_str(&self.content_type)
            .unwrap_or_else(|_| header::HeaderValue::from_static("application/octet-stream"));

        (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, content_type),
                (header::CONTENT_DISPOSITION, disposition),
            ],
            self.data,
        )
            .into_response()
    }
}