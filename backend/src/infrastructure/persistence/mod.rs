//! リポジトリの sqlx（SQLite）実装。SQL はバインドパラメータのみで組み立てる。

mod account_repository;
mod community_member_repository;
mod community_repository;
mod event_repository;

pub use account_repository::SqliteAccountRepository;
pub use community_member_repository::SqliteCommunityMemberRepository;
pub use community_repository::SqliteCommunityRepository;
pub use event_repository::SqliteEventRepository;

use crate::domain::shared::RepositoryError;

/// sqlx のエラーをリポジトリのエラーに変換する。
///
/// sqlx のエラーメッセージにはクエリ引数（メールアドレス・パスワードハッシュ等）が含まれ得るため、
/// メッセージは出さず、操作名とエラー種別だけをログに残す。一意制約違反は呼び出し側が扱うためログしない。
pub(crate) fn db_error(operation: &'static str) -> impl FnOnce(sqlx::Error) -> RepositoryError {
    move |err| {
        if matches!(&err, sqlx::Error::Database(e) if e.is_unique_violation()) {
            return RepositoryError::UniqueViolation;
        }
        let kind = match err {
            sqlx::Error::Database(_) => "Database",
            sqlx::Error::Io(_) => "Io",
            sqlx::Error::PoolTimedOut => "PoolTimedOut",
            sqlx::Error::RowNotFound => "RowNotFound",
            _ => "Other",
        };
        eprintln!("[error] {operation}: sqlx error kind={kind}");
        RepositoryError::Unavailable
    }
}
