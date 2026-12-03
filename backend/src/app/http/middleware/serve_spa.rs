use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use ferro::{HttpResponse, Middleware, Next, Request, Response, async_trait};
use http::{Method, StatusCode};

use super::{is_json_response, map_response};
use crate::app::exceptions::ApiError;
use crate::support::url::percent_decode;

/// 死活監視と API ドキュメント（SPA に横取りさせないパス）
fn is_system_path(path: &str) -> bool {
    matches!(path, "/docs" | "/openapi.json" | "/health")
}

/// 本番配信時、ブラウザのページ遷移（`Accept: text/html`）は API と同じパス
/// （例: `/communities/<id>`）でも SPA の index.html を返す。API 呼び出し（JSON）はそのまま通す。
/// SPA の応答には配信用の Cache-Control を付ける（index.html は毎回再検証、ハッシュ付きアセットは長期キャッシュ）。
pub struct ServeSpa {
    dist: Arc<PathBuf>,
}

impl ServeSpa {
    pub fn new(dist: Arc<PathBuf>) -> Self {
        Self { dist }
    }
}

#[async_trait]
impl Middleware for ServeSpa {
    async fn handle(&self, req: Request, next: Next) -> Response {
        let path = req.path().to_string();
        let is_system = is_system_path(&path);
        let wants_html = req
            .header("accept")
            .is_some_and(|v| v.contains("text/html"));
        if req.method() == Method::GET && wants_html && !is_system {
            return index_html(&self.dist).await;
        }
        map_response(next(req).await, |res| {
            if is_json_response(&res) || is_system || !(200..300).contains(&res.status_code()) {
                return res;
            }
            let cache = if is_hashed_asset(&path) {
                "public, max-age=31536000, immutable"
            } else {
                "no-cache"
            };
            res.header("Cache-Control", cache)
        })
    }
}

/// どのルートにも一致しないリクエスト（SPA 配信時の fallback。Laravel の `Route::fallback`）。
/// ビルド済みの静的ファイルを返し、なければ index.html（クライアント側ルーティング）。
pub async fn serve_static(dist: &Path, req: &Request) -> Response {
    if req.method() != Method::GET {
        return Err(HttpResponse::from(ApiError::new(
            StatusCode::METHOD_NOT_ALLOWED,
            "METHOD_NOT_ALLOWED",
            "Method not allowed",
        ))
        .header("Allow", "GET,HEAD"));
    }
    match asset_path(dist, req.path()) {
        Some(file) => match tokio::fs::read(&file).await {
            Ok(bytes) => {
                let mime = mime_guess::from_path(&file).first_or_octet_stream();
                Ok(HttpResponse::bytes(bytes).header("Content-Type", mime.as_ref()))
            }
            Err(_) => index_html(dist).await,
        },
        None => index_html(dist).await,
    }
}

/// URL のパスを配信ディレクトリ内のファイルに解決する。`..` などで外へ出るパスは `None`
fn asset_path(dist: &Path, url_path: &str) -> Option<PathBuf> {
    let decoded = percent_decode(url_path)?;
    let relative = Path::new(decoded.trim_start_matches('/'));
    let safe = relative
        .components()
        .all(|c| matches!(c, Component::Normal(_)));
    (safe && !relative.as_os_str().is_empty())
        .then(|| dist.join(relative))
        .filter(|p| p.is_file())
}

async fn index_html(dist: &Path) -> Response {
    let bytes = tokio::fs::read(dist.join("index.html"))
        .await
        .map_err(|_| HttpResponse::from(ApiError::not_found()))?;
    Ok(HttpResponse::bytes(bytes)
        .header("Content-Type", "text/html; charset=utf-8")
        .header("Cache-Control", "no-cache"))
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

#[cfg(test)]
mod tests {
    use super::{asset_path, is_hashed_asset};
    use meetup_test_macros::describe;

    describe!("静的アセットの配信", {
        test!(
            "配信ディレクトリの外を指すパスは解決しない",
            {
                let dist = std::env::temp_dir();
                assert_eq!(asset_path(&dist, "/../etc/passwd"), None);
                assert_eq!(asset_path(&dist, "/%2e%2e/etc/passwd"), None);
                assert_eq!(asset_path(&dist, "/"), None);
            }
        );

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
