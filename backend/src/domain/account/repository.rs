use std::future::Future;

use super::{Account, AccountId, Email};
use crate::domain::shared::RepositoryError;

/// アカウントの永続化ポート
pub trait AccountRepository: Send + Sync {
    fn find_by_id(
        &self,
        id: &AccountId,
    ) -> impl Future<Output = Result<Option<Account>, RepositoryError>> + Send;

    fn find_by_email(
        &self,
        email: &Email,
    ) -> impl Future<Output = Result<Option<Account>, RepositoryError>> + Send;

    fn save(&self, account: &Account) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
