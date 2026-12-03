//! アプリケーション層（ユースケース）。
//!
//! Laravel DDD の **Action クラス**に相当する。1 ユースケース = 1 構造体で、依存（リポジトリ等のポート）を
//! フィールドに持ち、`execute` で調整（orchestration）だけを行う。ドメインロジックは `domain` に委譲し、
//! `Utc::now()` や ID 生成は呼び出し側（controller）から受け取る。
//! ポートはジェネリクスで受けるため、単体テストではインメモリの偽実装を差し込める。

pub mod auth;
pub mod community;
pub mod event;

/// リポジトリの失敗をユースケースのエラーの `Internal` に変換する（`?` で伝播させるため）。
macro_rules! internal_on_repository_error {
    ($($error:ident),+ $(,)?) => {$(
        impl From<$crate::domain::shared::RepositoryError> for $error {
            fn from(_: $crate::domain::shared::RepositoryError) -> Self {
                Self::Internal
            }
        }
    )+};
}

pub(crate) use internal_on_repository_error;
