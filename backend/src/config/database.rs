/// データベースの設定
#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    /// `DATABASE_URL`（既定 `file:./dev.db`）
    pub url: String,
}

impl DatabaseConfig {
    pub(super) fn from_lookup(env: impl Fn(&str) -> Option<String>) -> Self {
        Self {
            url: env("DATABASE_URL").unwrap_or_else(|| "file:./dev.db".to_string()),
        }
    }
}
