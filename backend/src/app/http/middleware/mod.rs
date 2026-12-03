//! HTTP ミドルウェア（Laravel の `app/Http/Middleware` 相当）。ferro の `Middleware` trait で実装し、
//! 配線は `bootstrap::app`（グローバルミドルウェアとして `app::http::kernel` が実行する）。
//!
//! 外側から: `SecurityHeaders` → `ThrottleRequests` → `SetCacheHeaders` → `ServeSpa`（SPA 配信時のみ）
//! → `EnsureJsonBody` → ルート

mod authenticate;
mod ensure_json_body;
mod security_headers;
mod serve_spa;
mod set_cache_headers;
mod throttle_requests;

pub use authenticate::Auth;
pub use ensure_json_body::{BODY_LIMIT_BYTES, BodyLength, EnsureJsonBody};
pub use security_headers::SecurityHeaders;
pub use serve_spa::{ServeSpa, serve_static};
pub use set_cache_headers::SetCacheHeaders;
pub use throttle_requests::{RateLimiter, ThrottleRequests};

use ferro::{HttpResponse, Response};

/// 応答ヘッダの値（大文字小文字を区別しない）
fn response_header<'a>(res: &'a HttpResponse, name: &str) -> Option<&'a str> {
    res.headers()
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.as_str())
}

/// 応答が JSON か（API の応答とそれ以外 = SPA / Swagger UI を見分ける）
fn is_json_response(res: &HttpResponse) -> bool {
    response_header(res, "content-type").is_some_and(|v| v.starts_with("application/json"))
}

/// ferro のハンドラはエラーも `Err(HttpResponse)` で返すため、成功・失敗の両方に同じ加工をする
fn map_response(res: Response, f: impl FnOnce(HttpResponse) -> HttpResponse) -> Response {
    match res {
        Ok(r) => Ok(f(r)),
        Err(r) => Err(f(r)),
    }
}
