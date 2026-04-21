use axum::http::StatusCode;
use axum::response::IntoResponse;

pub async fn health() -> impl IntoResponse {
    StatusCode::OK
}

pub async fn metrics() -> impl IntoResponse {
    let body = format!(
        "# HELP leanote_info Application info\n\
         # TYPE leanote_info gauge\n\
         leanote_info{{version=\"0.1.0\"}} 1\n"
    );
    ([("content-type", "text/plain; version=0.0.4; charset=utf-8")], body)
}