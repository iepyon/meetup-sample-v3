//! Unit テスト（Laravel の `tests/Unit` 相当）。
//!
//! HTTP を通さず、公開 API を直接検証する:
//! - `domain` — エンティティ・値オブジェクトの不変条件と状態遷移
//! - `application` — Action（ユースケース）をインメモリのリポジトリで検証する
//! - `http` — 検証ルールと FormRequest
//! - `config` — 環境変数の読み取り
//!
//! 非公開の関数（ミドルウェアの内部など）のテストは各モジュールの `#[cfg(test)]` に置く。
//! 絞り込み: `cargo test -p meetup-backend --test unit domain::`

#[path = "../support/mod.rs"]
mod support;

mod application;
mod config_test;
mod domain;
mod http;
