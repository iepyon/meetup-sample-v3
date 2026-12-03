use ferro::{HttpResponse, Request};
use http::StatusCode;
use serde_json::json;

use super::respond;
use crate::app::exceptions::ApiResult;
use crate::app::http::openapi;
use crate::app::providers::AppState;

/// GET /health - 死活監視
pub async fn health(_state: AppState, _req: Request) -> ApiResult<HttpResponse> {
    respond(StatusCode::OK, json!({ "status": "ok" }))
}

/// GET /openapi.json - OpenAPI ドキュメント
pub async fn openapi_json(_state: AppState, _req: Request) -> ApiResult<HttpResponse> {
    respond(StatusCode::OK, openapi::document())
}

/// GET /docs - Swagger UI
pub async fn docs(_state: AppState, _req: Request) -> ApiResult<HttpResponse> {
    Ok(HttpResponse::text(openapi::SWAGGER_UI_HTML)
        .header("Content-Type", "text/html; charset=utf-8"))
}
