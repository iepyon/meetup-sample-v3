use std::collections::HashMap;

use axum::body::Bytes;
use axum::extract::rejection::PathRejection;
use axum::extract::{FromRequest, FromRequestParts, Path, Request};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use super::rules::{self, JsonObject};
use crate::app::exceptions::{ApiError, ApiResult};
use crate::domain::shared::Page;

/// 検証前のリクエスト入力（ルートパラメータ・クエリ文字列・ボディ）
pub struct RequestInput {
    params: HashMap<String, String>,
    query: Option<String>,
    body: Bytes,
}

impl RequestInput {
    /// リクエストから入力を取り出す。ボディの読み取りに失敗した場合（上限超過など）は axum の応答をそのまま返す。
    pub async fn extract<S: Send + Sync>(
        req: Request,
        state: &S,
        has_body: bool,
    ) -> Result<Self, Response> {
        let (mut parts, body) = req.into_parts();
        // ルートパラメータのないルートは空として扱う。それ以外の失敗（不正な UTF-8 など）は
        // axum の 400 をそのまま返す（normalize_error_responses が `BAD_REQUEST` の JSON にする）
        let params =
            match Path::<HashMap<String, String>>::from_request_parts(&mut parts, state).await {
                Ok(Path(p)) => p,
                Err(PathRejection::MissingPathParams(_)) => HashMap::new(),
                Err(rejection) => return Err(rejection.into_response()),
            };
        let query = parts.uri.query().map(str::to_string);
        let body = if has_body {
            let req = Request::from_parts(parts, body);
            Bytes::from_request(req, state)
                .await
                .map_err(IntoResponse::into_response)?
        } else {
            Bytes::new()
        };
        Ok(Self {
            params,
            query,
            body,
        })
    }

    /// 値を直接与えて組み立てる（FormRequest の Unit テスト用。本番の経路は `extract`）
    pub fn new(params: HashMap<String, String>, query: Option<&str>, body: &str) -> Self {
        Self {
            params,
            query: query.map(str::to_string),
            body: Bytes::copy_from_slice(body.as_bytes()),
        }
    }

    /// UUID 形式のルートパラメータ（`request/params/{name}`）
    pub fn uuid_param(&self, name: &str) -> ApiResult<String> {
        let value = self.params.get(name).map(String::as_str).unwrap_or("");
        rules::uuid_param(name, value)
    }

    /// クエリ文字列。デコードできなければ 400
    pub fn query(&self) -> ApiResult<HashMap<String, String>> {
        let Some(raw) = &self.query else {
            return Ok(HashMap::new());
        };
        serde_urlencoded::from_str(raw)
            .map_err(|_| ApiError::new(StatusCode::BAD_REQUEST, "BAD_REQUEST", "Bad request"))
    }

    /// `limit` / `offset`
    pub fn page(&self) -> ApiResult<Page> {
        rules::page_params(&self.query()?)
    }

    /// JSON オブジェクトのボディ。空・非 JSON は 400
    pub fn json(&self) -> ApiResult<JsonObject> {
        rules::json_object(&self.body)
    }
}
