use ferro::Request;

use crate::app::exceptions::{ApiError, ApiResult};
use crate::app::providers::AppState;
use crate::domain::account::AccountId;

/// リクエストの認証状態（Laravel の `Auth` / `$request->user()` 相当）。
///
/// `Authorization: Bearer <JWT>` を検証した結果を持つだけで、作成時には拒否しない。
/// 認証必須かどうかは controller が `authenticated()` で決める
/// （FormRequest の検証 400 を認証の 401 より先に返すため）。
/// ferro の `Auth` はセッション前提のため使わず、ステートレスな JWT ガードで判定する。
pub struct Auth(Option<AccountId>);

impl Auth {
    /// 認証済みならアカウント ID（認証任意のエンドポイント用）
    pub fn id(&self) -> Option<&AccountId> {
        self.0.as_ref()
    }

    /// 認証必須。未認証・無効なトークンなら 401
    pub fn authenticated(&self) -> ApiResult<AccountId> {
        self.0.clone().ok_or_else(ApiError::unauthorized)
    }
}

impl Auth {
    /// リクエストのトークンを検証する（Laravel の `Auth::guard('api')->user()` 相当）
    pub fn from_request(state: &AppState, req: &Request) -> Self {
        Self(
            bearer_token(req.header("authorization")).and_then(|token| state.guard().verify(token)),
        )
    }
}

/// `Authorization: Bearer <token>` のトークン部分
fn bearer_token(header: Option<&str>) -> Option<&str> {
    header?.strip_prefix("Bearer ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use meetup_test_macros::describe;

    describe!("認証ヘッダ", {
        test!("Bearer 形式のトークンだけを取り出す", {
            assert_eq!(bearer_token(Some("Bearer abc")), Some("abc"));
            assert_eq!(bearer_token(Some("abc")), None);
            assert_eq!(bearer_token(Some("Basic abc")), None);
            assert_eq!(bearer_token(None), None);
        });

        test!("未認証で認証必須にすると 401 になる", {
            let error = Auth(None).authenticated().unwrap_err();
            assert_eq!(error.status, http::StatusCode::UNAUTHORIZED);
            assert_eq!(
                Auth(Some(AccountId::new("a"))).authenticated().unwrap(),
                AccountId::new("a")
            );
        });
    });
}
