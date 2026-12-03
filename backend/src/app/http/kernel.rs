//! HTTP カーネル（Laravel の `app/Http/Kernel.php` 相当）。
//!
//! 接続を受け付け、グローバルミドルウェア → ルーティング（ferro の `Router`）→ コントローラーの順に処理する。
//! ferro 組み込みの `Server` は使わない。待ち受けポートを外から渡せず（E2E の空きポート 0 が使えない）、
//! 停止もできず、Redis / グローバルなサービスコンテナ・`/_ferro/*` のデバッグ用エンドポイントを伴うため。
//!
//! ferro のルーターに無い HTTP の振る舞いはここで補う:
//! - メソッド不一致は 405 + `Allow`（ferro は 404 にする。OPTIONS も 204 を合成せず 405 にする）
//! - HEAD は GET として処理し、ボディを捨てる
//! - どのルートにも一致しなければ fallback（API のみ: 404 の JSON / SPA 配信時: 静的ファイル）
//! - hyper が解析したボディの長さを `BodyLength` として渡す（`EnsureJsonBody` の上限検査が使う）
//! - 遅いクライアント（slowloris）対策: ヘッダ・ボディの読み取りに時間制限、同時接続数に上限

use std::convert::Infallible;
use std::future::Future;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use ferro::middleware::{BoxedMiddleware, MiddlewareChain};
use ferro::routing::BoxedHandler;
use ferro::{FerroBody, HttpResponse, Request, Response, Router};
use http::{Method, StatusCode};
use http_body_util::Full;
use hyper::body::{Body as _, Incoming};
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use tokio::net::TcpListener;
use tokio::sync::Semaphore;

use super::middleware::{BodyLength, serve_static};
use crate::app::exceptions::ApiError;

/// ルーティングで扱うメソッド（ferro の Router が持つ表）
const ROUTED_METHODS: [Method; 5] = [
    Method::GET,
    Method::POST,
    Method::PUT,
    Method::PATCH,
    Method::DELETE,
];

/// リクエストヘッダを読み終えるまでの上限（keep-alive の待機中も含む）
const HEADER_READ_TIMEOUT: Duration = Duration::from_secs(10);
/// 1 リクエストの処理（ボディの受信を含む）の上限
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// 同時に扱う接続数の上限。超えた分は空くまで accept しない
const MAX_CONNECTIONS: usize = 1024;
/// accept の失敗（ファイル記述子の枯渇など）が続くときに CPU を使い切らないための待ち
const ACCEPT_BACKOFF: Duration = Duration::from_millis(100);

/// どのルートにも一致しないときの応答
#[derive(Clone)]
pub enum Fallback {
    /// API のみ: 404 の JSON
    NotFound,
    /// ビルド済み SPA を配信する
    Spa(Arc<PathBuf>),
}

#[derive(Clone)]
pub struct HttpKernel {
    middleware: Arc<Vec<BoxedMiddleware>>,
    dispatcher: Arc<BoxedHandler>,
}

impl HttpKernel {
    pub fn new(router: Router, middleware: Vec<BoxedMiddleware>, fallback: Fallback) -> Self {
        let router = Arc::new(router);
        let dispatcher: BoxedHandler = Box::new(move |req: Request| {
            let router = Arc::clone(&router);
            let fallback = fallback.clone();
            Box::pin(async move { dispatch(&router, &fallback, req).await })
                as Pin<Box<dyn Future<Output = Response> + Send>>
        });
        Self {
            middleware: Arc::new(middleware),
            dispatcher: Arc::new(dispatcher),
        }
    }

    /// 1 リクエストを処理する。`peer` はレート制限が参照する接続元
    pub async fn handle(
        &self,
        mut req: hyper::Request<Incoming>,
        peer: SocketAddr,
    ) -> hyper::Response<FerroBody> {
        req.extensions_mut().insert(peer);
        let length = BodyLength(req.body().size_hint().exact());
        req.extensions_mut().insert(length);
        let is_head = req.method() == Method::HEAD;
        if is_head {
            *req.method_mut() = Method::GET;
        }
        let mut chain = MiddlewareChain::new();
        chain.extend(self.middleware.iter().cloned());
        let handled = chain.execute(Request::new(req), Arc::clone(&self.dispatcher));
        let res = match tokio::time::timeout(REQUEST_TIMEOUT, handled).await {
            Ok(res) => res.unwrap_or_else(|res| res),
            Err(_) => request_timeout(),
        }
        .into_hyper();
        if is_head {
            let (parts, _) = res.into_parts();
            return hyper::Response::from_parts(parts, FerroBody::Full(Full::new(Bytes::new())));
        }
        res
    }

    /// `listener` で待ち受け、`shutdown` が完了したら新しい接続の受け付けをやめる
    pub async fn serve(self, listener: TcpListener, shutdown: impl Future<Output = ()>) {
        tokio::pin!(shutdown);
        let slots = Arc::new(Semaphore::new(MAX_CONNECTIONS));
        loop {
            let accepted = tokio::select! {
                accepted = accept(&listener, &slots) => accepted,
                () = &mut shutdown => return,
            };
            let Some((stream, peer, slot)) = accepted else {
                return;
            };
            let kernel = self.clone();
            tokio::spawn(async move {
                let service = service_fn(move |req| {
                    let kernel = kernel.clone();
                    async move { Ok::<_, Infallible>(kernel.handle(req, peer).await) }
                });
                // 接続ごとの失敗（クライアントの切断・タイムアウトなど）はサーバ全体に影響させない
                let _ = hyper::server::conn::http1::Builder::new()
                    .timer(TokioTimer::new())
                    .header_read_timeout(HEADER_READ_TIMEOUT)
                    .serve_connection(TokioIo::new(stream), service)
                    .await;
                drop(slot);
            });
        }
    }
}

type Accepted = (
    tokio::net::TcpStream,
    SocketAddr,
    tokio::sync::OwnedSemaphorePermit,
);

/// 接続の枠が空くのを待ってから accept する。一時的な失敗では止めずに少し待って続ける。
/// 枠のセマフォが閉じられた（起こらない）ときだけ `None`
async fn accept(listener: &TcpListener, slots: &Arc<Semaphore>) -> Option<Accepted> {
    let slot = Arc::clone(slots).acquire_owned().await.ok()?;
    loop {
        match listener.accept().await {
            Ok((stream, peer)) => return Some((stream, peer, slot)),
            Err(_) => tokio::time::sleep(ACCEPT_BACKOFF).await,
        }
    }
}

/// 処理が時間内に終わらなかった（ボディが届かないなど）
fn request_timeout() -> HttpResponse {
    ApiError::new(
        StatusCode::REQUEST_TIMEOUT,
        "REQUEST_TIMEOUT",
        "Request timed out",
    )
    .into_response()
}

async fn dispatch(router: &Router, fallback: &Fallback, req: Request) -> Response {
    let method = req.method().clone();
    let path = req.path().to_string();
    if ROUTED_METHODS.contains(&method)
        && let Some((handler, params, pattern)) = router.match_route(&method, &path)
    {
        return handler(req.with_params(params).with_route_pattern(pattern)).await;
    }
    let allowed = allowed_methods(router, &path);
    if !allowed.is_empty() {
        return Err(HttpResponse::from(ApiError::new(
            StatusCode::METHOD_NOT_ALLOWED,
            "METHOD_NOT_ALLOWED",
            "Method not allowed",
        ))
        .header("Allow", allowed.join(",")));
    }
    match fallback {
        Fallback::NotFound => Err(ApiError::not_found().into()),
        Fallback::Spa(dist) => serve_static(dist, &req).await,
    }
}

/// パスに登録されているメソッド（GET があれば HEAD も）
fn allowed_methods(router: &Router, path: &str) -> Vec<&'static str> {
    let mut allowed = Vec::new();
    for method in &ROUTED_METHODS {
        if router.match_route(method, path).is_some() {
            allowed.push(method_name(method));
            if *method == Method::GET {
                allowed.push("HEAD");
            }
        }
    }
    allowed
}

fn method_name(method: &Method) -> &'static str {
    match *method {
        Method::GET => "GET",
        Method::POST => "POST",
        Method::PUT => "PUT",
        Method::PATCH => "PATCH",
        _ => "DELETE",
    }
}
