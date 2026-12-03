//! テスト基盤（Laravel の `Tests\TestCase` / `TestResponse` / Factory 相当）。
//!
//! Feature テストのバイナリが `#[path = "../support/mod.rs"] mod support;` で読み込む
//! （Unit テストは HTTP を通さないため使わない）。

mod factories;
mod test_case;
mod test_response;

pub use factories::event_payload;
pub use test_case::TestCase;

pub use http::{Request, StatusCode};

/// テストのリクエストボディ（`Body::default()` で空、`Body::from(..)` で文字列）
pub type Body = http_body_util::Full<bytes::Bytes>;
pub use serde_json::{Value, json};

/// テスト用の JWT 署名鍵（32 バイト以上）
pub const TEST_JWT_SECRET: &str = "feature-test-signing-key-0123456789abcdef";
