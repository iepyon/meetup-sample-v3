use std::net::SocketAddr;

use http::Request;
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioExecutor;
use meetup_backend::config::ThrottleConfig;
use meetup_backend::infrastructure::database;
use meetup_backend::{AppState, Application};
use serde_json::Value;
use sqlx::SqlitePool;
use tokio::net::TcpListener;
use tokio::sync::oneshot;

use super::factories::User;
use super::test_response::TestResponse;
use super::{Body, TEST_JWT_SECRET};

/// テストごとに独立したアプリケーション（インメモリ SQLite）。
/// Laravel の `RefreshDatabase` を使う `TestCase` に相当する。
///
/// ferro にはルーターを直接呼ぶ手段（axum の `oneshot` 相当）が無いため、
/// HTTP カーネルを 127.0.0.1 の空きポートで起動し、実際の HTTP で呼ぶ。テストが終わると停止する。
pub struct TestCase {
    addr: SocketAddr,
    client: Client<HttpConnector, Body>,
    pool: SqlitePool,
    _shutdown: oneshot::Sender<()>,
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
        let kernel = configure(Application::configure(AppState::new(
            pool.clone(),
            TEST_JWT_SECRET,
        )))
        .create();
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind free port");
        let addr = listener.local_addr().expect("bound address");
        let (shutdown, stopped) = oneshot::channel::<()>();
        tokio::spawn(kernel.serve(listener, async {
            let _ = stopped.await;
        }));
        Self {
            addr,
            client: Client::builder(TokioExecutor::new()).build_http(),
            pool,
            _shutdown: shutdown,
        }
    }

    /// 待ち受けているアドレス（HTTP クライアントでは作れない壊れたリクエストを生の TCP で送るテスト用）
    pub fn addr(&self) -> SocketAddr {
        self.addr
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

    pub async fn patch(&self, uri: &str) -> TestResponse {
        self.request().patch(uri).await
    }

    pub async fn delete(&self, uri: &str) -> TestResponse {
        self.request().delete(uri).await
    }

    /// 組み立て済みのリクエストをそのまま送る（ヘッダやボディの形式を細かく指定するテスト用）
    /// URI はパス（`/communities` など）で書く。
    pub async fn send(&self, req: Request<Body>) -> TestResponse {
        let (mut parts, body) = req.into_parts();
        let path = parts
            .uri
            .path_and_query()
            .map_or("/", |p| p.as_str())
            .to_string();
        parts.uri = format!("http://{}{path}", self.addr)
            .parse()
            .expect("valid uri");
        let res = self
            .client
            .request(Request::from_parts(parts, body))
            .await
            .expect("server responds");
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
            None => builder.body(Body::default()),
        }
        .expect("valid request");
        self.case.send(req).await
    }
}
