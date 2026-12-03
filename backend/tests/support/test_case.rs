use axum::Router;
use axum::body::Body;
use axum::http::Request;
use meetup_backend::config::ThrottleConfig;
use meetup_backend::infrastructure::database;
use meetup_backend::{AppState, Application};
use serde_json::Value;
use sqlx::SqlitePool;
use tower::ServiceExt;

use super::TEST_JWT_SECRET;
use super::factories::User;
use super::test_response::TestResponse;

/// テストごとに独立したアプリケーション（インメモリ SQLite・ポートは開かず `oneshot` で直接呼ぶ）。
/// Laravel の `RefreshDatabase` を使う `TestCase` に相当する。
pub struct TestCase {
    app: Router,
    pool: SqlitePool,
}

impl TestCase {
    /// レート制限なしのアプリ（通常の Feature テスト）
    pub async fn new() -> Self {
        Self::build(|app| app.with_throttle(ThrottleConfig::disabled())).await
    }

    /// アプリの組み立てを差し替える（レート制限・SPA 配信のテスト用）
    pub async fn build(configure: impl FnOnce(Application) -> Application) -> Self {
        let pool = database::connect("sqlite::memory:")
            .await
            .expect("in-memory database");
        let app = configure(Application::configure(AppState::new(
            pool.clone(),
            TEST_JWT_SECRET,
        )))
        .create();
        Self { app, pool }
    }

    /// DB を直接操作する（API で作れない状態を用意するとき。Laravel の Eloquent 直更新に相当）
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// 未認証のリクエスト
    pub fn request(&self) -> PendingRequest<'_> {
        PendingRequest {
            case: self,
            headers: Vec::new(),
        }
    }

    /// 指定ユーザーとして認証したリクエスト（Laravel の `actingAs`）
    pub fn acting_as(&self, user: &User) -> PendingRequest<'_> {
        self.request().with_token(&user.token)
    }

    pub async fn get_json(&self, uri: &str) -> TestResponse {
        self.request().get_json(uri).await
    }

    pub async fn post_json(&self, uri: &str, body: Value) -> TestResponse {
        self.request().post_json(uri, body).await
    }

    pub async fn post(&self, uri: &str) -> TestResponse {
        self.request().post(uri).await
    }

    pub async fn patch(&self, uri: &str) -> TestResponse {
        self.request().patch(uri).await
    }

    pub async fn delete(&self, uri: &str) -> TestResponse {
        self.request().delete(uri).await
    }

    /// 組み立て済みのリクエストをそのまま送る（ヘッダやボディの形式を細かく指定するテスト用）
    pub async fn send(&self, req: Request<Body>) -> TestResponse {
        let res = self.app.clone().oneshot(req).await.expect("infallible");
        TestResponse::from_response(res).await
    }
}

/// 送信前のリクエスト（ヘッダを積んでから HTTP メソッドで送る）
pub struct PendingRequest<'a> {
    case: &'a TestCase,
    headers: Vec<(String, String)>,
}

impl PendingRequest<'_> {
    pub fn with_header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    /// `Authorization: Bearer <token>`
    pub fn with_token(self, token: &str) -> Self {
        self.with_header("authorization", &format!("Bearer {token}"))
    }

    pub async fn get_json(self, uri: &str) -> TestResponse {
        self.call("GET", uri, None).await
    }

    pub async fn post_json(self, uri: &str, body: Value) -> TestResponse {
        self.call("POST", uri, Some(body)).await
    }

    /// ボディなしの POST
    pub async fn post(self, uri: &str) -> TestResponse {
        self.call("POST", uri, None).await
    }

    pub async fn patch(self, uri: &str) -> TestResponse {
        self.call("PATCH", uri, None).await
    }

    pub async fn delete(self, uri: &str) -> TestResponse {
        self.call("DELETE", uri, None).await
    }

    pub async fn call(self, method: &str, uri: &str, body: Option<Value>) -> TestResponse {
        let mut builder = Request::builder().method(method).uri(uri);
        for (name, value) in &self.headers {
            builder = builder.header(name, value);
        }
        let req = match body {
            Some(body) => builder
                .header("content-type", "application/json")
                .body(Body::from(body.to_string())),
            None => builder.body(Body::empty()),
        }
        .expect("valid request");
        self.case.send(req).await
    }
}
