use bytes::Bytes;
use http::{HeaderMap, StatusCode};
use http_body_util::BodyExt;
use hyper::Response;
use hyper::body::Incoming;
use serde_json::Value;

/// 応答とアサーション（Laravel の `TestResponse` 相当）。アサーションは `&Self` を返し、続けて書ける。
///
/// ```ignore
/// case.acting_as(&owner)
///     .post_json("/communities", body)
///     .await
///     .assert_created()
///     .assert_json_path("community.visibility", "PRIVATE");
/// ```
pub struct TestResponse {
    status: StatusCode,
    headers: HeaderMap,
    body: Bytes,
}

impl TestResponse {
    pub(super) async fn from_response(res: Response<Incoming>) -> Self {
        let status = res.status();
        let headers = res.headers().clone();
        let body = res
            .into_body()
            .collect()
            .await
            .expect("readable body")
            .to_bytes();
        Self {
            status,
            headers,
            body,
        }
    }

    pub fn status(&self) -> StatusCode {
        self.status
    }

    pub fn headers(&self) -> &HeaderMap {
        &self.headers
    }

    /// ヘッダの値（なければ `None`）
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok())
    }

    /// ボディの JSON（JSON でなければ `Value::Null`）
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }

    /// `a.b.0.c` 形式のパスで JSON の値を取り出す
    pub fn json_path(&self, path: &str) -> Value {
        path.split('.')
            .filter(|key| !key.is_empty())
            .fold(self.json(), |value, key| match key.parse::<usize>() {
                Ok(index) => value.get(index).cloned().unwrap_or(Value::Null),
                Err(_) => value.get(key).cloned().unwrap_or(Value::Null),
            })
    }

    /// `a.b` の文字列値（ID の取り出し用）
    pub fn string(&self, path: &str) -> String {
        match self.json_path(path) {
            Value::String(s) => s,
            other => panic!(
                "{path} は文字列ではありません: {other}\n{}",
                self.describe()
            ),
        }
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    fn describe(&self) -> String {
        format!("status={} body={}", self.status, self.text())
    }

    // ------------------------------------------------------------
    // ステータス
    // ------------------------------------------------------------

    #[track_caller]
    pub fn assert_status(&self, expected: StatusCode) -> &Self {
        assert_eq!(self.status, expected, "{}", self.describe());
        self
    }

    #[track_caller]
    pub fn assert_ok(&self) -> &Self {
        self.assert_status(StatusCode::OK)
    }

    #[track_caller]
    pub fn assert_created(&self) -> &Self {
        self.assert_status(StatusCode::CREATED)
    }

    #[track_caller]
    pub fn assert_no_content(&self) -> &Self {
        self.assert_status(StatusCode::NO_CONTENT)
    }

    #[track_caller]
    pub fn assert_unauthorized(&self) -> &Self {
        self.assert_status(StatusCode::UNAUTHORIZED)
    }

    #[track_caller]
    pub fn assert_forbidden(&self) -> &Self {
        self.assert_status(StatusCode::FORBIDDEN)
    }

    #[track_caller]
    pub fn assert_not_found(&self) -> &Self {
        self.assert_status(StatusCode::NOT_FOUND)
    }

    /// エラー応答 `{ code, message }` のステータスとコード
    #[track_caller]
    pub fn assert_error(&self, status: StatusCode, code: &str) -> &Self {
        self.assert_status(status).assert_json_path("code", code)
    }

    /// 400 VALIDATION_ERROR
    #[track_caller]
    pub fn assert_validation_error(&self) -> &Self {
        self.assert_error(StatusCode::BAD_REQUEST, "VALIDATION_ERROR")
    }

    // ------------------------------------------------------------
    // JSON
    // ------------------------------------------------------------

    #[track_caller]
    pub fn assert_json_path(&self, path: &str, expected: impl Into<Value>) -> &Self {
        assert_eq!(
            self.json_path(path),
            expected.into(),
            "JSON パス {path}: {}",
            self.describe()
        );
        self
    }

    /// パスの最後のキーが存在しない（`null` の値は「存在する」とみなす。Laravel の `assertJsonMissingPath`）
    #[track_caller]
    pub fn assert_json_missing(&self, path: &str) -> &Self {
        let (parent, key) = path.rsplit_once('.').unwrap_or(("", path));
        let parent = self.json_path(parent);
        let present = match key.parse::<usize>() {
            Ok(index) => parent.as_array().is_some_and(|a| index < a.len()),
            Err(_) => parent.as_object().is_some_and(|o| o.contains_key(key)),
        };
        assert!(
            !present,
            "JSON パス {path} は存在しないはず: {}",
            self.describe()
        );
        self
    }

    /// パスの配列の要素数
    #[track_caller]
    pub fn assert_json_count(&self, path: &str, expected: usize) -> &Self {
        let len = self.json_path(path).as_array().map_or(0, Vec::len);
        assert_eq!(
            len,
            expected,
            "JSON パス {path} の要素数: {}",
            self.describe()
        );
        self
    }

    // ------------------------------------------------------------
    // ヘッダ
    // ------------------------------------------------------------

    #[track_caller]
    pub fn assert_header(&self, name: &str, expected: &str) -> &Self {
        assert_eq!(
            self.header(name),
            Some(expected),
            "ヘッダ {name}: {:?}",
            self.headers
        );
        self
    }

    #[track_caller]
    pub fn assert_header_missing(&self, name: &str) -> &Self {
        assert!(
            self.header(name).is_none(),
            "ヘッダ {name} は付かないはず: {:?}",
            self.headers
        );
        self
    }
}
