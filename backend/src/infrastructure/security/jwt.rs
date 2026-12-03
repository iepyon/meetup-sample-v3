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
/// 鍵と検証条件は起動時に 1 度だけ作り、リクエストごとに作り直さない。
#[derive(Clone)]
pub struct JwtGuard {
    keys: Arc<Keys>,
}

struct Keys {
    encoding: EncodingKey,
    decoding: DecodingKey,
    validation: Validation,
}

impl JwtGuard {
    pub fn new(secret: impl AsRef<[u8]>) -> Self {
        let secret = secret.as_ref();
        let mut validation = Validation::new(Algorithm::HS256);
        validation.leeway = 0;
        Self {
            keys: Arc::new(Keys {
                encoding: EncodingKey::from_secret(secret),
                decoding: DecodingKey::from_secret(secret),
                validation,
            }),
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
        encode(&Header::new(Algorithm::HS256), &claims, &self.keys.encoding).map_err(|_| TokenError)
    }

    /// 署名・アルゴリズム（HS256 のみ）・有効期限（猶予なし）を検証し、アカウント ID を返す
    pub fn verify(&self, token: &str) -> Option<AccountId> {
        decode::<Claims>(token, &self.keys.decoding, &self.keys.validation)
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
