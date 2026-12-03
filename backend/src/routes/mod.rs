//! ルート定義（Laravel の `routes/` 相当）
//!
//! - `api` — JSON API（`routes/api.php`）
//! - `web` — 死活監視と API ドキュメント（`routes/web.php`）
//!
//! ルートパラメータ名（`{id}` / `{memberId}`）は検証エラーの文言（`request/params/<name>`）と
//! OpenAPI のパラメータ名を兼ねる。

pub mod api;
pub mod web;
