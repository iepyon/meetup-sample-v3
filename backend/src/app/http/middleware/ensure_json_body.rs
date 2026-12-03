use axum::body::HttpBody;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::app::exceptions::ApiError;

/// ボディ付きリクエストは `application/json` のみ受け付ける（415）。
/// text/plain の単純リクエストで、他サイトからプリフライトなしに登録・ログインを叩かれるのを防ぐ。
pub async fn ensure_json_body(req: Request, next: Next) -> Response {
    let has_body = req.body().size_hint().exact() != Some(0);
    let is_json = req
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .is_some_and(|mime| mime.trim().eq_ignore_ascii_case("application/json"));
    if has_body && !is_json {
        return ApiError::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "UNSUPPORTED_MEDIA_TYPE",
            "Content-Type must be application/json",
        )
        .into_response();
    }
    next.run(req).await
}
