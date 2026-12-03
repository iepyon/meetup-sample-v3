//! Meetup コミュニティ管理 API
//!
//! Laravel 風の Rust フレームワーク [ferro-rs](https://crates.io/crates/ferro-rs) の上に、
//! Laravel の構成（`app/` `bootstrap/` `config/` `routes/` `database/`）に DDD の層を組み合わせる。
//! 依存の向きは `app`（HTTP）→ `application`（ユースケース）→ `domain` ← `infrastructure`（アダプタ）。
//!
//! | モジュール | Laravel の対応 | 役割 |
//! |---|---|---|
//! | `bootstrap` | `bootstrap/app.php` | ルートとミドルウェアを組み立てて HTTP カーネルにする |
//! | `config` | `config/*.php` / `.env` | 環境変数を型付きの設定にする |
//! | `routes` | `routes/api.php` / `web.php` | URL とコントローラーの対応 |
//! | `app::http` | `app/Http` | Kernel / Controllers / Requests / Resources / Middleware |
//! | `app::policies` | `app/Policies` | 認可 |
//! | `app::exceptions` | `app/Exceptions` | エラー → HTTP 応答 |
//! | `app::providers` | `app/Providers` | サービスコンテナ（依存の組み立て） |
//! | `application` | Actions | ユースケース（調整のみ） |
//! | `domain` | Domain | エンティティ・値オブジェクト・ドメインイベント・リポジトリ trait |
//! | `infrastructure` | — | sqlx のリポジトリ・マイグレーション・JWT・bcrypt |
//! | `support` | `Illuminate\Support` | 小さな補助関数 |

pub mod app;
pub mod application;
pub mod bootstrap;
pub mod config;
pub mod domain;
pub mod infrastructure;
pub mod routes;
pub mod support;

pub use app::http::kernel::HttpKernel;
pub use app::providers::AppState;
pub use bootstrap::Application;
