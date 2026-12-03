use crate::domain::account::{Account, AccountRepository, Email, PasswordHasher};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginError {
    InvalidCredentials,
    Internal,
}

crate::application::internal_on_repository_error!(LoginError);

/// メールアドレスとパスワードを照合する（Laravel の `Auth::attempt` 相当）。トークン発行は controller が行う。
pub struct AttemptLogin<'a, A, H> {
    pub accounts: &'a A,
    pub hasher: &'a H,
}

impl<A: AccountRepository, H: PasswordHasher> AttemptLogin<'_, A, H> {
    pub async fn execute(&self, email: &Email, password: String) -> Result<Account, LoginError> {
        let account = self.accounts.find_by_email(email).await?;
        // 未登録でも同じ計算量の検証を行い、応答時間で登録有無を判別されないようにする
        let hash = account.as_ref().map(|a| a.password_hash.clone());
        let valid = self
            .hasher
            .verify(password, hash)
            .await
            .map_err(|_| LoginError::Internal)?;
        match account {
            Some(account) if valid => Ok(account),
            _ => Err(LoginError::InvalidCredentials),
        }
    }
}
