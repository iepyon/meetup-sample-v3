use std::path::PathBuf;
use std::sync::Arc;

use ferro::Router;
use ferro::middleware::{BoxedMiddleware, into_boxed};

use crate::app::http::kernel::{Fallback, HttpKernel};
use crate::app::http::middleware::{
    EnsureJsonBody, RateLimiter, SecurityHeaders, ServeSpa, SetCacheHeaders, ThrottleRequests,
};
use crate::app::providers::AppState;
use crate::config::ThrottleConfig;
use crate::routes;

/// HTTP アプリケーションのビルダー（Laravel 11 の
/// `Application::configure()->withRouting()->withMiddleware()->create()` 相当）。
///
/// ```ignore
/// let kernel = Application::configure(state)
///     .with_throttle(config.app.throttle)
///     .with_frontend(config.app.frontend_dist)
///     .create();
/// kernel.serve(listener, shutdown_signal).await;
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

    /// ルート（ferro の `Router`）とグローバルミドルウェアを組み立てて HTTP カーネルにする。
    /// SPA 配信もレート制限・Cache-Control・セキュリティヘッダの内側に置く。
    pub fn create(self) -> HttpKernel {
        let router = routes::web::routes(Router::new(), &self.state);
        let router = routes::api::routes(router, &self.state);
        let dist = self.frontend_dist.map(|dist| Arc::new(PathBuf::from(dist)));

        // 先に積んだものほど外側（先に実行される）
        let mut middleware: Vec<BoxedMiddleware> = vec![
            into_boxed(SecurityHeaders),
            into_boxed(ThrottleRequests(Arc::new(RateLimiter::new(self.throttle)))),
            into_boxed(SetCacheHeaders),
        ];
        if let Some(dist) = &dist {
            middleware.push(into_boxed(ServeSpa::new(Arc::clone(dist))));
        }
        middleware.push(into_boxed(EnsureJsonBody));

        let fallback = dist.map_or(Fallback::NotFound, Fallback::Spa);
        HttpKernel::new(router, middleware, fallback)
    }
}
