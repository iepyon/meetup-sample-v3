use ferro::{Middleware, Next, Request, Response, async_trait};
use http::StatusCode;
use http::header::{CONTENT_LENGTH, TRANSFER_ENCODING};

use crate::app::exceptions::ApiError;

/// リクエストボディの上限（旧 express.json() の既定 100kb と同じ）
pub const BODY_LIMIT_BYTES: u64 = 100 * 1024;

/// hyper が解析したボディの長さ（`HttpKernel` が extensions に入れる）。
///
/// `Some(n)` は `Content-Length: n`、`None` は長さのない（chunked）ボディ。
/// ヘッダを文字列で読むと、同名ヘッダの重複や非 ASCII の値で hyper の解釈と食い違い、
/// 上限検査をすり抜けられるため、実際に読む側（hyper）のフレーミングを正とする。
#[derive(Clone, Copy, Debug)]
pub struct BodyLength(pub Option<u64>);

/// ボディ付きリクエストの形式を検査する（ルートより手前）。
///
/// - `application/json` 以外は 415。text/plain の単純リクエストで、他サイトからプリフライトなしに
///   登録・ログインを叩かれるのを防ぐ
/// - `Content-Length` が上限を超えれば 413。ferro はボディを上限なしで読むため、読む前にここで弾く
/// - 長さのない（chunked）ボディは上限を検査できないため 411
pub struct EnsureJsonBody;

#[async_trait]
impl Middleware for EnsureJsonBody {
    async fn handle(&self, req: Request, next: Next) -> Response {
        if let Some(error) = check_body(&req) {
            return Err(error.into());
        }
        next(req).await
    }
}

fn check_body(req: &Request) -> Option<ApiError> {
    let length = body_length(req);
    let has_body = length != Some(0);
    if !has_body {
        return None;
    }
    let is_json = req
        .content_type()
        .and_then(|v| v.split(';').next())
        .is_some_and(|mime| mime.trim().eq_ignore_ascii_case("application/json"));
    if !is_json {
        return Some(ApiError::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "UNSUPPORTED_MEDIA_TYPE",
            "Content-Type must be application/json",
        ));
    }
    match length {
        Some(n) if n > BODY_LIMIT_BYTES => Some(ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "PAYLOAD_TOO_LARGE",
            "Request body too large",
        )),
        Some(_) => None,
        None => Some(ApiError::new(
            StatusCode::LENGTH_REQUIRED,
            "LENGTH_REQUIRED",
            "Content-Length is required",
        )),
    }
}

/// ボディの長さ。kernel を通らない経路では、ヘッダの有無で安全側（長さ不明）に倒す
fn body_length(req: &Request) -> Option<u64> {
    if let Some(BodyLength(length)) = req.inner().extensions.get::<BodyLength>() {
        return *length;
    }
    let headers = req.headers();
    if headers.contains_key(TRANSFER_ENCODING) {
        return None;
    }
    match headers.get(CONTENT_LENGTH) {
        None => Some(0),
        Some(value) => Some(
            value
                .to_str()
                .ok()
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(u64::MAX),
        ),
    }
}
