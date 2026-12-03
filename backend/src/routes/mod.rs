//! ルート定義（Laravel の `routes/` 相当）
//!
//! - `api` — JSON API（`routes/api.php`）
//! - `web` — 死活監視と API ドキュメント（`routes/web.php`）
//!
//! ルートパラメータ名（`{id}` / `{memberId}`）は検証エラーの文言（`request/params/<name>`）と
//! OpenAPI のパラメータ名を兼ねる。

pub mod api;
pub mod web;

use std::future::Future;

use ferro::{HttpResponse, Request, Response};

use crate::app::exceptions::ApiResult;
use crate::app::providers::AppState;

/// controller のアクションにサービスコンテナを結び付け、ferro のハンドラにする
/// （ferro のハンドラは `Fn(Request)` で状態を受け取れないため、アプリのインスタンスごとに閉じ込める）。
pub(crate) fn action<F, Fut>(
    state: &AppState,
    controller: F,
) -> impl Fn(Request) -> std::pin::Pin<Box<dyn Future<Output = Response> + Send>> + Send + Sync + 'static
where
    F: Fn(AppState, Request) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ApiResult<HttpResponse>> + Send + 'static,
{
    let state = state.clone();
    move |req| {
        let response = controller(state.clone(), req);
        Box::pin(async move { response.await.map_err(HttpResponse::from) })
    }
}
