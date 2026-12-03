use ferro::{Middleware, Next, Request, Response, async_trait};
use http::Method;

use super::{map_response, response_header};

/// 未ログインで到達できる公開 GET パスか（一覧・詳細・メンバー一覧・イベント一覧）
pub(super) fn is_public_read_path(path: &str) -> bool {
    let mut segments = path.trim_end_matches('/').split('/').skip(1);
    let parts = [
        segments.next(),
        segments.next(),
        segments.next(),
        segments.next(),
    ];
    matches!(
        parts,
        [Some("communities"), None, ..]
            | [Some("communities"), Some(_), None, _]
            | [
                Some("communities"),
                Some(_),
                Some("members" | "events"),
                None
            ]
    )
}

/// Cache-Control と Vary を付ける。既定は `private, no-store`。
/// 共有キャッシュに載せるのは未ログインの公開 GET の成功応答だけ（エラーや 404 を他の利用者に返さない）。
pub struct SetCacheHeaders;

#[async_trait]
impl Middleware for SetCacheHeaders {
    async fn handle(&self, req: Request, next: Next) -> Response {
        let is_public_read = req.method() == Method::GET && is_public_read_path(req.path());
        let has_auth = req.header("authorization").is_some();
        map_response(next(req).await, |res| {
            let status = res.status_code();
            // 内側（SPA 配信）で配信用の Cache-Control を決めた応答は上書きしない
            let res = if response_header(&res, "cache-control").is_some() {
                res
            } else if is_public_read && !has_auth && (200..300).contains(&status) {
                res.header(
                    "Cache-Control",
                    "public, max-age=30, stale-while-revalidate=60",
                )
            } else {
                res.header("Cache-Control", "private, no-store")
            };
            res.append_header("Vary", "Authorization, Accept")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::is_public_read_path;
    use meetup_test_macros::describe;

    describe!("キャッシュヘッダ", {
        test!("公開 GET パスを判定できる", {
            assert!(is_public_read_path("/communities"));
            assert!(is_public_read_path("/communities/"));
            assert!(is_public_read_path("/communities/abc"));
            assert!(is_public_read_path("/communities/abc/members"));
            assert!(is_public_read_path("/communities/abc/events"));
            assert!(!is_public_read_path("/auth/me"));
            assert!(!is_public_read_path("/communities/abc/members/me"));
            assert!(!is_public_read_path("/communities/abc/other"));
        });
    });
}
