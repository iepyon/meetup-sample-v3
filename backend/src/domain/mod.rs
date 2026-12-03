//! ドメイン層（DDD の境界づけられたコンテキスト）。
//!
//! フレームワーク（ferro / sqlx）に依存しない。エンティティ・値オブジェクト・ドメインエラー・
//! ドメインイベントと、永続化の**ポート**（リポジトリ trait）だけを置く。
//! 実装（アダプタ）は `infrastructure`、ユースケースは `application` に置く。

pub mod account;
pub mod community;
pub mod event;
pub mod shared;
