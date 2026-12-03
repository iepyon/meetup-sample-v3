use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ferro::{HttpResponse, Middleware, Next, Request, Response, async_trait};
use http::{HeaderMap, Method, StatusCode};

use crate::app::exceptions::ApiError;

use super::set_cache_headers::is_public_read_path;
use crate::config::ThrottleConfig;

// ============================================================
// レート制限（IP ベース・固定ウィンドウ）
// ============================================================

const WINDOW: Duration = Duration::from_secs(60);
const GLOBAL_LIMIT: u32 = 300;
const PUBLIC_READ_LIMIT: u32 = 60;
/// バケット数がこの値を超えたら、期限切れのウィンドウを掃除する（メモリの無制限な増加を防ぐ）
const EVICT_THRESHOLD: usize = 10_000;
/// 掃除後もこの数を超える場合（偽装 IP の大量送信など）は、新規キーを受け付けず拒否する
const MAX_BUCKETS: usize = 50_000;
/// ログイン・登録のブルートフォース / bcrypt による CPU 消費対策（IP あたり/分）
const AUTH_LIMIT: u32 = 20;

/// (種別, IP) → (ウィンドウ開始時刻, カウント)
type Buckets = HashMap<(&'static str, String), (Instant, u32)>;

pub struct RateLimiter {
    enabled: bool,
    /// true のとき X-Forwarded-For の末尾（信頼する 1 段のプロキシが付与）を使う。
    /// 既定は false（直接公開時にヘッダ偽装で制限を回避されないよう、接続元 IP を使う）
    trust_proxy: bool,
    buckets: Mutex<Buckets>,
}

impl RateLimiter {
    pub fn new(config: ThrottleConfig) -> Self {
        Self {
            enabled: config.enabled,
            trust_proxy: config.trust_proxy,
            buckets: Mutex::new(HashMap::new()),
        }
    }

    /// 上限内なら true。
    fn check(&self, kind: &'static str, ip: &str, limit: u32) -> bool {
        if !self.enabled {
            return true;
        }
        // poison されても（fail-open にせず）内部状態を引き継いで継続する
        let mut buckets = self
            .buckets
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let now = Instant::now();
        if buckets.len() >= EVICT_THRESHOLD {
            buckets.retain(|_, (started, _)| now.duration_since(*started) < WINDOW);
        }
        // 掃除後も多すぎる場合（偽装 IP の大量送信など）は、新規キーを受け付けず拒否する
        if buckets.len() >= MAX_BUCKETS && !buckets.contains_key(&(kind, ip.to_string())) {
            return false;
        }
        let entry = buckets.entry((kind, ip.to_string())).or_insert((now, 0));
        if now.duration_since(entry.0) >= WINDOW {
            *entry = (now, 0);
        }
        entry.1 += 1;
        entry.1 <= limit
    }
}

/// レート制限のキー。IPv6 は /64 単位にまとめる（1 契約で大量に持てるアドレスを替えて回避されないよう）。
fn rate_limit_key(ip: IpAddr) -> String {
    match ip {
        IpAddr::V4(v4) => v4.to_string(),
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => v4.to_string(),
            None => {
                let s = v6.segments();
                format!("{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3])
            }
        },
    }
}

/// X-Forwarded-For の 1 要素を IP にする。`IP:port` / `[v6]:port` 形式（Azure 等のプロキシ）も受け付ける。
fn parse_forwarded_ip(value: &str) -> Option<IpAddr> {
    let value = value.trim();
    value
        .parse::<IpAddr>()
        .ok()
        .or_else(|| value.parse::<SocketAddr>().ok().map(|s| s.ip()))
}

/// リバースプロキシ 1 段を信頼し、X-Forwarded-For の末尾を採用する（`trust proxy: 1` 相当）。
/// 同名ヘッダが複数行ある場合は最後の行（信頼するプロキシが追加した行）を使う。
/// IP として解釈できない値は使わず接続元 IP にする（任意文字列でバケットを増やされないよう）。
/// 接続元は `app::http::kernel` がリクエストの extensions に入れた `SocketAddr`。
fn client_ip(headers: &HeaderMap, peer: Option<SocketAddr>, trust_proxy: bool) -> String {
    let forwarded = trust_proxy
        .then(|| headers.get_all("x-forwarded-for").iter().next_back())
        .flatten()
        .and_then(|v| v.to_str().ok())
        .and_then(|xff| xff.split(',').next_back())
        .and_then(parse_forwarded_ip);
    forwarded
        .or_else(|| peer.map(|p| p.ip()))
        .map(rate_limit_key)
        .unwrap_or_else(|| "unknown".to_string())
}

/// 429。制限中のクライアントに keep-alive で接続を持たせ続けないよう、接続も閉じる
fn too_many_requests() -> Response {
    let res: HttpResponse = ApiError::new(
        StatusCode::TOO_MANY_REQUESTS,
        "TOO_MANY_REQUESTS",
        "リクエストが多すぎます。しばらく待ってください",
    )
    .into();
    Err(res.header("connection", "close"))
}

/// レート制限（Laravel の `throttle` ミドルウェア相当）。
/// 全体・未ログインで読める公開 GET・ログイン/登録の 3 種類のバケットで、IP あたり/分の回数を制限する。
///
/// カウンタはアプリのインスタンスごとに持つ（ferro 組み込みの `Throttle` はプロセス共通のキャッシュに数え、
/// 接続元 IP も参照できないため使わない）。
pub struct ThrottleRequests(pub Arc<RateLimiter>);

#[async_trait]
impl Middleware for ThrottleRequests {
    async fn handle(&self, req: Request, next: Next) -> Response {
        let limiter = &self.0;
        let peer = req.inner().extensions.get::<SocketAddr>().copied();
        let ip = client_ip(req.headers(), peer, limiter.trust_proxy);
        if !limiter.check("global", &ip, GLOBAL_LIMIT) {
            return too_many_requests();
        }
        let method = req.method().clone();
        let path = req.path();
        if method == Method::GET
            && is_public_read_path(path)
            && !limiter.check("public", &ip, PUBLIC_READ_LIMIT)
        {
            return too_many_requests();
        }
        if method == Method::POST
            && matches!(path, "/auth/login" | "/auth/register")
            && !limiter.check("auth", &ip, AUTH_LIMIT)
        {
            return too_many_requests();
        }
        next(req).await
    }
}

#[cfg(test)]
mod tests;
