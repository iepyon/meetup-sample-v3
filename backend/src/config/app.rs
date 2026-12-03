/// サーバ・配信の設定
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// 待ち受けポート（`PORT`、既定 3000）
    pub port: u16,
    /// ビルド済み SPA のディレクトリ（`FRONTEND_DIST`）。指定時は API と同一オリジンで配信する
    pub frontend_dist: Option<String>,
    pub throttle: ThrottleConfig,
}

/// レート制限の設定
#[derive(Debug, Clone, Copy)]
pub struct ThrottleConfig {
    /// `RATE_LIMIT_DISABLED=true` で無効（既定は有効）
    pub enabled: bool,
    /// `TRUST_PROXY=true` のとき X-Forwarded-For の末尾（信頼する 1 段のプロキシが付与）を使う。
    /// 既定は false（直接公開時にヘッダ偽装で制限を回避されないよう、接続元 IP を使う）
    pub trust_proxy: bool,
}

impl Default for ThrottleConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            trust_proxy: false,
        }
    }
}

impl ThrottleConfig {
    /// レート制限なし（統合テスト・E2E 用）
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            trust_proxy: false,
        }
    }
}

impl AppConfig {
    pub(super) fn from_lookup(env: impl Fn(&str) -> Option<String>) -> Self {
        Self {
            port: env("PORT").and_then(|p| p.parse().ok()).unwrap_or(3000),
            frontend_dist: env("FRONTEND_DIST").filter(|d| !d.is_empty()),
            throttle: ThrottleConfig {
                enabled: env("RATE_LIMIT_DISABLED").as_deref() != Some("true"),
                trust_proxy: env("TRUST_PROXY").as_deref() == Some("true"),
            },
        }
    }
}
