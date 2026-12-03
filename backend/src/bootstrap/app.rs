use std::sync::Arc;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware::{from_fn, from_fn_with_state};
use tower_http::services::{ServeDir, ServeFile};

use crate::app::http::controllers::system_controller;
use crate::app::http::middleware::{
    RateLimiter, ensure_json_body, normalize_error_responses, security_headers,
    serve_spa_for_html_navigation, set_cache_headers, throttle_requests,
};
use crate::app::providers::AppState;
use crate::config::ThrottleConfig;
use crate::routes;

/// リクエストボディの上限（旧 express.json() の既定 100kb と同じ）
const BODY_LIMIT_BYTES: usize = 100 * 1024;

/// HTTP アプリケーションのビルダー（Laravel 11 の
/// `Application::configure()->withRouting()->withMiddleware()->create()` 相当）。
///
/// ```ignore
/// let router = Application::configure(state)
///     .with_throttle(config.app.throttle)
///     .with_frontend(config.app.frontend_dist)
///     .create();
/// ```
pub struct Application {
    state: AppState,
    throttle: ThrottleConfig,
    frontend_dist: Option<String>,
}

impl Application {
    /// 既定: レート制限は有効、SPA は配信しない（API のみ）
    pub fn configure(state: AppState) -> Self {
        Self {
            state,
            throttle: ThrottleConfig::default(),
            frontend_dist: None,
        }
    }

    pub fn with_throttle(mut self, throttle: ThrottleConfig) -> Self {
        self.throttle = throttle;
        self
    }

    /// ビルド済み SPA を同一オリジンで配信する（本番・E2E 用）
    pub fn with_frontend(mut self, frontend_dist: Option<String>) -> Self {
        self.frontend_dist = frontend_dist;
        self
    }

    /// ルートとミドルウェアを組み立てる。
    /// SPA 配信もレート制限・Cache-Control・セキュリティヘッダの内側に置く
    /// （layer の後で fallback を差し替えると、新しい fallback には layer がかからないため）。
    pub fn create(self) -> Router {
        let router = Router::new()
            .merge(routes::web::routes())
            .merge(routes::api::routes());
        let router = match self.frontend_dist {
            Some(dist) => {
                let index = ServeFile::new(format!("{dist}/index.html"));
                let dist = Arc::new(dist);
                router
                    .fallback_service(ServeDir::new(dist.as_str()).fallback(index))
                    .layer(from_fn(move |req, next| {
                        serve_spa_for_html_navigation(Arc::clone(&dist), req, next)
                    }))
            }
            None => router.fallback(system_controller::not_found),
        };
        let limiter = Arc::new(RateLimiter::new(self.throttle));
        // 後に積んだ layer ほど外側（先に実行される）
        router
            .layer(DefaultBodyLimit::max(BODY_LIMIT_BYTES))
            .layer(from_fn(ensure_json_body))
            .layer(from_fn(set_cache_headers))
            .layer(from_fn_with_state(limiter, throttle_requests))
            .layer(from_fn(normalize_error_responses))
            .layer(from_fn(security_headers))
            .with_state(self.state)
    }
}
