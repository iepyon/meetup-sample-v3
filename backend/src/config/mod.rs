//! 設定（Laravel の `config/*.php` 相当）。環境変数を起動時に一度だけ読み、型付きの値にする。
//!
//! 読み取りは `from_lookup` に関数を渡して行う。本番は `std::env::var`、テストは固定の表を渡せる。

pub mod app;
pub mod auth;
pub mod database;

pub use app::{AppConfig, ThrottleConfig};
pub use auth::{AuthConfig, JWT_SECRET_MIN_BYTES};
pub use database::DatabaseConfig;

/// アプリケーション全体の設定
#[derive(Debug, Clone)]
pub struct Config {
    pub app: AppConfig,
    pub auth: AuthConfig,
    pub database: DatabaseConfig,
}

impl Config {
    /// プロセスの環境変数から読む。必須値が不正なら起動を拒否するためのメッセージを返す。
    pub fn from_env() -> Result<Self, String> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    pub fn from_lookup(env: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        Ok(Self {
            app: AppConfig::from_lookup(&env),
            auth: AuthConfig::from_lookup(&env)?,
            database: DatabaseConfig::from_lookup(&env),
        })
    }
}
