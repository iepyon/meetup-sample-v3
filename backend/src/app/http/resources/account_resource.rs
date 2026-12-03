use serde::Serialize;

use crate::domain::account::Account;
use crate::support::time::to_iso;

/// アカウント（`passwordHash` は含めない）
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountResource {
    pub id: String,
    pub name: String,
    pub email: String,
    pub created_at: String,
}

impl From<&Account> for AccountResource {
    fn from(account: &Account) -> Self {
        Self {
            id: account.id.to_string(),
            name: account.name.clone(),
            email: account.email.as_str().to_string(),
            created_at: to_iso(&account.created_at),
        }
    }
}
