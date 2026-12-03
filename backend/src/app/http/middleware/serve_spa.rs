use std::sync::Arc;

use axum::body::Body;
use axum::extract::Request;
use axum::http::header::{ACCEPT, CACHE_CONTROL};
use axum::http::{HeaderValue, Method};
use axum::middleware::Next;
use axum::response::Response;
use tower::ServiceExt;
use tower_http::services::ServeFile;

use super::is_json_response;

/// 本番配信時、ブラウザのページ遷移（`Accept: text/html`）は API と同じパス
/// （例: `/communities/<id>`）でも SPA の index.html を返す。API 呼び出し（JSON）はそのまま通す。
/// SPA の応答には配信用の Cache-Control を付ける（index.html は毎回再検証、ハッシュ付きアセットは長期キャッシュ）。
pub async fn serve_spa_for_html_navigation(
    dist: Arc<String>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path();
    let is_system = matches!(path, "/docs" | "/openapi.json" | "/health");
    let hashed = is_hashed_asset(path);
    let wants_html = req
        .headers()
        .get(ACCEPT)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("text/html"));
    if req.method() == Method::GET && wants_html && !is_system {
        let index = ServeFile::new(format!("{dist}/index.html"));
        // ServeFile のエラー型は Infallible
        let Ok(res) = index.oneshot(req).await;
        let mut res = res.map(Body::new);
        set_cache(&mut res, "no-cache");
        return res;
    }
    let mut res = next.run(req).await;
    if !is_json_response(&res) && !is_system && res.status().is_success() {
        set_cache(
            &mut res,
            if hashed {
                "public, max-age=31536000, immutable"
            } else {
                "no-cache"
            },
        );
    }
    res
}

/// trunk が出力するハッシュ付きアセット（例: `meetup-frontend-<16 桁 hex>_bg.wasm`）か。
/// 内容が変わると名前も変わるため、長期キャッシュしてよい。
fn is_hashed_asset(path: &str) -> bool {
    let file = path.rsplit('/').next().unwrap_or_default();
    let Some((stem, ext)) = file.rsplit_once('.') else {
        return false;
    };
    let stem = stem.strip_suffix("_bg").unwrap_or(stem);
    matches!(ext, "js" | "wasm" | "css")
        && stem.rsplit_once('-').is_some_and(|(_, hash)| {
            hash.len() == 16 && hash.chars().all(|c| c.is_ascii_hexdigit())
        })
}

fn set_cache(res: &mut Response, value: &'static str) {
    res.headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static(value));
}

#[cfg(test)]
mod tests {
    use super::is_hashed_asset;
    use meetup_test_macros::describe;

    describe!("静的アセットの配信", {
        test!(
            "trunk のハッシュ付きアセットだけを長期キャッシュの対象にする",
            {
                assert!(is_hashed_asset("/meetup-frontend-5d3e04fd1c160851_bg.wasm"));
                assert!(is_hashed_asset("/meetup-frontend-2bd9def59dec682a.js"));
                assert!(is_hashed_asset("/input-90c05ea414850b4a.css"));
                assert!(!is_hashed_asset("/index.html"));
                assert!(!is_hashed_asset("/communities"));
                assert!(!is_hashed_asset("/app.js"));
            }
        );
    });
}
