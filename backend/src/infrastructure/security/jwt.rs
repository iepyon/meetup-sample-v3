use std::sync::Arc;

use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

use crate::domain::account::AccountId;

/// トークン有効期限（24 時間）
const TOKEN_EXPIRY_SECONDS: u64 = 86_400;

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    #[serde(rename = "accountId")]
    account_id: String,
    iat: u64,
    exp: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenError;

/// HS256 の JWT を発行・検証するガード（Laravel の認証ガード相当）。
/// 署名鍵の妥当性（32 バイト以上）は起動時に `config::auth` で検証する。
#[derive(Clone)]
pub struct JwtGuard {
    secret: Arc<String>,
}

impl JwtGuard {
    pub fn new(secret: impl Into<String>) -> Self {
        Self {
            secret: Arc::new(secret.into()),
        }
    }

    /// アカウントのアクセストークンを発行する
    pub fn issue(&self, account_id: &AccountId) -> Result<String, TokenError> {
        let iat = now_seconds();
        let claims = Claims {
            account_id: account_id.as_str().to_string(),
            iat,
            exp: iat + TOKEN_EXPIRY_SECONDS,
        };
        encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
        .map_err(|_| TokenError)
    }

    /// 署名・アルゴリズム（HS256 のみ）・有効期限（猶予なし）を検証し、アカウント ID を返す
    pub fn verify(&self, token: &str) -> Option<AccountId> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.leeway = 0;
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.secret.as_bytes()),
            &validation,
        )
        .ok()
        .map(|data| AccountId::new(data.claims.account_id))
    }
}

fn now_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests;
