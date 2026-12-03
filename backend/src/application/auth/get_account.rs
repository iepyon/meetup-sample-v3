use crate::domain::account::{Account, AccountId, AccountRepository};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GetAccountError {
    AccountNotFound,
    Internal,
}

crate::application::internal_on_repository_error!(GetAccountError);

/// 認証済みアカウントの取得（トークン発行後に削除された場合は AccountNotFound）
pub struct GetAccount<'a, A> {
    pub accounts: &'a A,
}

impl<A: AccountRepository> GetAccount<'_, A> {
    pub async fn execute(&self, id: &AccountId) -> Result<Account, GetAccountError> {
        self.accounts
            .find_by_id(id)
            .await?
            .ok_or(GetAccountError::AccountNotFound)
    }
}
