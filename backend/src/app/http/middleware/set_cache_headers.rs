use axum::extract::Request;
use axum::http::header::{AUTHORIZATION, CACHE_CONTROL, VARY};
use axum::http::{HeaderValue, Method};
use axum::middleware::Next;
use axum::response::Response;

/// 未ログインで到達できる公開 GET パスか（一覧・詳細・メンバー一覧・イベント一覧）
pub(super) fn is_public_read_path(path: &str) -> bool {
    let segments: Vec<&str> = path.trim_end_matches('/').split('/').skip(1).collect();
    matches!(
        segments.as_slice(),
        ["communities"] | ["communities", _] | ["communities", _, "members" | "events"]
    )
}

/// Cache-Control と Vary を付ける。既定は `private, no-store`。
/// 共有キャッシュに載せるのは未ログインの公開 GET の成功応答だけ（エラーや 404 を他の利用者に返さない）。
pub async fn set_cache_headers(req: Request, next: Next) -> Response {
    let is_public_read = req.method() == Method::GET && is_public_read_path(req.uri().path());
    let has_auth = req.headers().contains_key(AUTHORIZATION);
    let mut res = next.run(req).await;
    let value = if is_public_read && !has_auth && res.status().is_success() {
        "public, max-age=30, stale-while-revalidate=60"
    } else {
        "private, no-store"
    };
    let headers = res.headers_mut();
    // 内側（SPA 配信）で配信用の Cache-Control を決めた応答は上書きしない
    if !headers.contains_key(CACHE_CONTROL) {
        headers.insert(CACHE_CONTROL, HeaderValue::from_static(value));
    }
    headers.append(VARY, HeaderValue::from_static("Authorization, Accept"));
    res
}

#[cfg(test)]
mod tests {
    use super::is_public_read_path;
    use meetup_test_macros::describe;

    describe!("キャッシュヘッダ", {
        test!("公開 GET パスを判定できる", {
            assert!(is_public_read_path("/communities"));
            assert!(is_public_read_path("/communities/abc"));
            assert!(is_public_read_path("/communities/abc/members"));
            assert!(is_public_read_path("/communities/abc/events"));
            assert!(!is_public_read_path("/auth/me"));
            assert!(!is_public_read_path("/communities/abc/members/me"));
        });
    });
}
