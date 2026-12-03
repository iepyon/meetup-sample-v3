use chrono::{DateTime, Utc};

use super::email::Email;

crate::entity_id!(
    /// アカウント ID
    AccountId
);

/// アカウント集約。パスワードはハッシュでのみ保持する。
#[derive(Clone, PartialEq)]
pub struct Account {
    pub id: AccountId,
    pub name: String,
    pub email: Email,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
}

impl std::fmt::Debug for Account {
    // パスワードハッシュをログやパニックメッセージに出さない
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Account")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("email", &self.email)
            .field("password_hash", &"<redacted>")
            .field("created_at", &self.created_at)
            .finish()
    }
}

/// 登録時の入力。ID と時刻は呼び出し側（controller）が与える。
pub struct NewAccount {
    pub id: AccountId,
    pub name: String,
    pub email: Email,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
}

impl Account {
    /// アカウントを登録する（ファクトリ）。名前の長さなどの入力制約は境界で検証済み。
    pub fn register(input: NewAccount) -> Self {
        Self {
            id: input.id,
            name: input.name,
            email: input.email,
            password_hash: input.password_hash,
            created_at: input.created_at,
        }
    }
}
