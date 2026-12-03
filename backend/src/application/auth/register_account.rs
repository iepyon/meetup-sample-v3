use chrono::{DateTime, Utc};

use crate::domain::account::{
    Account, AccountId, AccountRepository, Email, NewAccount, PasswordHasher,
};
use crate::domain::shared::RepositoryError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterAccountError {
    DuplicateEmail,
    Internal,
}

crate::application::internal_on_repository_error!(RegisterAccountError);

pub struct RegisterAccountCommand {
    pub id: AccountId,
    pub name: String,
    pub email: Email,
    pub password: String,
    pub now: DateTime<Utc>,
}

/// アカウント登録: 重複チェック → パスワードのハッシュ化 → 永続化
pub struct RegisterAccount<'a, A, H> {
    pub accounts: &'a A,
    pub hasher: &'a H,
}

impl<A: AccountRepository, H: PasswordHasher> RegisterAccount<'_, A, H> {
    pub async fn execute(
        &self,
        command: RegisterAccountCommand,
    ) -> Result<Account, RegisterAccountError> {
        if self.accounts.find_by_email(&command.email).await?.is_some() {
            return Err(RegisterAccountError::DuplicateEmail);
        }

        let password_hash = self
            .hasher
            .hash(command.password)
            .await
            .map_err(|_| RegisterAccountError::Internal)?;
        let account = Account::register(NewAccount {
            id: command.id,
            name: command.name,
            email: command.email,
            password_hash,
            created_at: command.now,
        });

        // 同時登録で事前チェックをすり抜けた重複は、一意制約違反として同じエラーにする
        self.accounts.save(&account).await.map_err(|e| match e {
            RepositoryError::UniqueViolation => RegisterAccountError::DuplicateEmail,
            RepositoryError::Unavailable => RegisterAccountError::Internal,
        })?;
        Ok(account)
    }
}
