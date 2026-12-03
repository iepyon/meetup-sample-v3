use std::collections::HashMap;

use bytes::Bytes;
use ferro::Request;

use super::rules::{self, JsonObject};
use crate::app::exceptions::{ApiError, ApiResult};
use crate::domain::shared::Page;
use crate::support::url::percent_decode;

/// 検証前のリクエスト入力（ルートパラメータ・クエリ文字列・ボディ）
pub struct RequestInput {
    params: HashMap<String, String>,
    query: Option<String>,
    body: Bytes,
}

impl RequestInput {
    /// ferro のリクエストから入力を取り出す。`Request` は消費しない（後で `Auth` がヘッダを読むため）。
    ///
    /// ferro はルートパラメータをパーセントデコードしないので、ここでデコードする。
    /// 不正な UTF-8 になるパス（`%FF` など）は 400 `BAD_REQUEST`。
    pub async fn extract(req: &mut Request, has_body: bool) -> ApiResult<Self> {
        let params = req
            .params()
            .iter()
            .map(|(name, raw)| {
                percent_decode(raw)
                    .map(|value| (name.clone(), value))
                    .ok_or_else(ApiError::bad_request)
            })
            .collect::<ApiResult<HashMap<_, _>>>()?;
        let query = req.uri().query().map(str::to_string);
        let body = if has_body {
            req.body_bytes_mut()
                .await
                .map_err(|_| ApiError::bad_request())?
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
        serde_urlencoded::from_str(raw).map_err(|_| ApiError::bad_request())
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
