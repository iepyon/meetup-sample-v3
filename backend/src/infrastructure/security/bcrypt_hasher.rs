use crate::domain::account::{PasswordHashError, PasswordHasher};

/// bcrypt のコスト（旧実装と同じ 10）
const COST: u32 = 10;

/// 該当アカウントがないときの検証に使うダミー（cost 10 の有効なハッシュ。どのパスワードとも一致しない）
const DUMMY_HASH: &str = "$2b$10$CwTycUXWue0Thq9StjUM0uJ8.6vbWqBqEAl0pcnBmWUKRxpOyrT/G";

/// bcrypt によるパスワードハッシャー。CPU を占有するため blocking スレッドで実行する。
#[derive(Clone, Copy, Default)]
pub struct BcryptHasher;

impl PasswordHasher for BcryptHasher {
    async fn hash(&self, plain: String) -> Result<String, PasswordHashError> {
        tokio::task::spawn_blocking(move || bcrypt::hash(plain, COST))
            .await
            .map_err(|_| PasswordHashError)?
            .map_err(|_| PasswordHashError)
    }

    async fn verify(&self, plain: String, hash: Option<String>) -> Result<bool, PasswordHashError> {
        let found = hash.is_some();
        let hash = hash.unwrap_or_else(|| DUMMY_HASH.to_string());
        let matched = tokio::task::spawn_blocking(move || bcrypt::verify(plain, &hash))
            .await
            .map_err(|_| PasswordHashError)?
            // 保存値が bcrypt の形式でない場合は一致しないものとして扱う（旧実装と同じ）
            .unwrap_or(false);
        Ok(found && matched)
    }
}
