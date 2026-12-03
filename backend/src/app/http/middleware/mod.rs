//! HTTP ミドルウェア（Laravel の `app/Http/Middleware` 相当）。配線は `bootstrap::app`。
//!
//! 外側から: `security_headers` → `normalize_error_responses` → `throttle_requests`
//! → `set_cache_headers` → `ensure_json_body` → ボディ上限 → ルート

mod authenticate;
mod ensure_json_body;
mod normalize_error_responses;
mod security_headers;
mod serve_spa;
mod set_cache_headers;
mod throttle_requests;

pub use authenticate::Auth;
pub use ensure_json_body::ensure_json_body;
pub use normalize_error_responses::normalize_error_responses;
pub use security_headers::security_headers;
pub use serve_spa::serve_spa_for_html_navigation;
pub use set_cache_headers::set_cache_headers;
pub use throttle_requests::{RateLimiter, throttle_requests};

use axum::http::header::CONTENT_TYPE;
use axum::response::Response;

/// 応答が JSON か（API の応答とそれ以外 = SPA / Swagger UI を見分ける）
fn is_json_response(res: &Response) -> bool {
    res.headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("application/json"))
}
