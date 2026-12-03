//! Feature テスト（Laravel の `tests/Feature` 相当）。
//!
//! HTTP リクエストをアプリに送り、応答とその副作用を検証する。テストごとにインメモリ SQLite の
//! アプリを 127.0.0.1 の空きポートで起動し、実際の HTTP で呼ぶ。1 バイナリにまとめ、観点ごとにファイルを分ける。
//! 絞り込み: `cargo test -p meetup-backend --test feature member_test::`

#[path = "../support/mod.rs"]
mod support;

mod auth_test;
mod community_test;
mod event_test;
mod http_test;
mod member_list_test;
mod member_review_test;
mod member_test;
mod rate_limit_test;
mod spa_test;
