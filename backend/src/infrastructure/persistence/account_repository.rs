use sqlx::{FromRow, SqlitePool};

use super::db_error;
use crate::domain::account::{Account, AccountId, AccountRepository, Email};
use crate::domain::shared::RepositoryError;
use crate::support::time::{from_iso, to_iso};

#[derive(FromRow)]
struct AccountRow {
    id: String,
    name: String,
    email: String,
    password_hash: String,
    created_at: String,
}

impl From<AccountRow> for Account {
    fn from(row: AccountRow) -> Self {
        Self {
            id: AccountId::new(row.id),
            name: row.name,
            email: Email::from_trusted(row.email),
            password_hash: row.password_hash,
            created_at: from_iso(&row.created_at),
        }
    }
}

#[derive(Clone)]
pub struct SqliteAccountRepository {
    pool: SqlitePool,
}

impl SqliteAccountRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

impl AccountRepository for SqliteAccountRepository {
    async fn find_by_id(&self, id: &AccountId) -> Result<Option<Account>, RepositoryError> {
        sqlx::query_as::<_, AccountRow>("SELECT * FROM accounts WHERE id = ?")
            .bind(id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map(|row| row.map(Account::from))
            .map_err(db_error("accounts.find_by_id"))
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<Account>, RepositoryError> {
        // 小文字化前に登録された大文字混じりのアカウントもログインできるよう、DB 側も小文字で照合する
        sqlx::query_as::<_, AccountRow>("SELECT * FROM accounts WHERE lower(email) = ?")
            .bind(email.as_str())
            .fetch_optional(&self.pool)
            .await
            .map(|row| row.map(Account::from))
            .map_err(db_error("accounts.find_by_email"))
    }

    async fn save(&self, account: &Account) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO accounts (id, name, email, password_hash, created_at) \
             VALUES (?, ?, ?, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET name = excluded.name, \
             email = excluded.email, password_hash = excluded.password_hash",
        )
        .bind(account.id.as_str())
        .bind(&account.name)
        .bind(account.email.as_str())
        .bind(&account.password_hash)
        .bind(to_iso(&account.created_at))
        .execute(&self.pool)
        .await
        .map(|_| ())
        .map_err(db_error("accounts.save"))
    }
}
