use ferro::{Middleware, Next, Request, Response, async_trait};

use super::{is_json_response, map_response};

/// 全応答にセキュリティヘッダを付ける。CSP は JSON 応答にだけ付ける
/// （SPA の index.html は trunk のインラインローダー、/docs は CDN の Swagger UI を読むため別扱い）。
/// ferro 組み込みの `SecurityHeaders` は CSP に `unsafe-eval` を含むため使わない。
pub struct SecurityHeaders;

#[async_trait]
impl Middleware for SecurityHeaders {
    async fn handle(&self, req: Request, next: Next) -> Response {
        map_response(next(req).await, |res| {
            let is_json = is_json_response(&res);
            let res = res
                .header("X-Content-Type-Options", "nosniff")
                .header("X-Frame-Options", "DENY")
                .header("Referrer-Policy", "no-referrer");
            if is_json {
                res.header(
                    "Content-Security-Policy",
                    "default-src 'none'; frame-ancestors 'none'",
                )
            } else {
                res
            }
        })
    }
}
