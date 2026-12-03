//! テスト基盤（Laravel の `Tests\TestCase` / `TestResponse` / Factory 相当）。
//!
//! Feature テスト・Unit テストの両バイナリが `#[path = "../support/mod.rs"] mod support;` で読み込む。
//! バイナリごとに使わない関数があるため dead_code を許可する。
#![allow(dead_code, unused_imports)]

mod factories;
mod test_case;
mod test_response;

pub use factories::{CommunityFactory, User, event_payload};
pub use test_case::{PendingRequest, TestCase};
pub use test_response::TestResponse;

pub use axum::body::Body;
pub use axum::http::{Request, StatusCode};
pub use serde_json::{Value, json};

/// テスト用の JWT 署名鍵（32 バイト以上）
pub const TEST_JWT_SECRET: &str = "feature-test-signing-key-0123456789abcdef";
