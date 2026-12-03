use axum::Json;
use axum::response::{Html, IntoResponse, Response};
use serde_json::{Value, json};

use crate::app::exceptions::ApiError;
use crate::app::http::openapi;

/// GET /health - 死活監視
pub async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

/// GET /openapi.json - OpenAPI ドキュメント
pub async fn openapi_json() -> Json<Value> {
    Json(openapi::document())
}

/// GET /docs - Swagger UI
pub async fn docs() -> Html<&'static str> {
    Html(openapi::SWAGGER_UI_HTML)
}

/// どのルートにも一致しない（API のみの構成）
pub async fn not_found() -> Response {
    ApiError::not_found().into_response()
}
