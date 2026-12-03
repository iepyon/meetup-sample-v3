//! アプリケーションの HTTP 側（Laravel の `app/` 相当）。
//!
//! - `http` — Controllers / Requests（FormRequest）/ Resources（JsonResource）/ Middleware
//! - `policies` — 認可（Laravel の Policy）
//! - `exceptions` — `ApiError` とドメインエラーの HTTP への変換（例外ハンドラ）
//! - `providers` — サービスコンテナ（依存の組み立て）

pub mod exceptions;
pub mod http;
pub mod policies;
pub mod providers;
