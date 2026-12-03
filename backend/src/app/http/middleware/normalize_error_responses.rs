use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::ALLOW;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use super::is_json_response;
use crate::app::exceptions::ApiError;

/// axum 標準の本文なしエラー（405 / 413 / 415 など）を `{ code, message }` に揃える。
pub async fn normalize_error_responses(req: Request, next: Next) -> Response {
    let res = next.run(req).await;
    if is_json_response(&res) {
        return res;
    }
    let (code, message) = match res.status() {
        StatusCode::METHOD_NOT_ALLOWED => ("METHOD_NOT_ALLOWED", "Method not allowed"),
        StatusCode::PAYLOAD_TOO_LARGE => ("PAYLOAD_TOO_LARGE", "Request body too large"),
        StatusCode::UNSUPPORTED_MEDIA_TYPE => ("UNSUPPORTED_MEDIA_TYPE", "Unsupported media type"),
        StatusCode::BAD_REQUEST => ("BAD_REQUEST", "Bad request"),
        _ => return res,
    };
    let allow = res.headers().get(ALLOW).cloned();
    let mut replaced = ApiError::new(res.status(), code, message).into_response();
    if let Some(allow) = allow {
        replaced.headers_mut().insert(ALLOW, allow);
    }
    replaced
}
