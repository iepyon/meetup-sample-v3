//! インフラ層（ドメインのポートを実装するアダプタ）
//!
//! - `database` — SQLite 接続とマイグレーション（`backend/database/migrations`）
//! - `persistence` — リポジトリの sqlx 実装
//! - `security` — JWT ガードと bcrypt のパスワードハッシャー

pub mod database;
pub mod persistence;
pub mod security;
