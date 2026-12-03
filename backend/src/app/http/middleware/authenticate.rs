use axum::extract::FromRequestParts;
use axum::http::HeaderMap;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;

use crate::app::exceptions::{ApiError, ApiResult};
use crate::app::providers::AppState;
use crate::domain::account::AccountId;

/// リクエストの認証状態（Laravel の `Auth` / `$request->user()` 相当）。
///
/// `Authorization: Bearer <JWT>` を検証した結果を持つだけで、この extractor 自体は拒否しない。
/// 認証必須かどうかは controller が `authenticated()` で決める
/// （FormRequest の検証 400 を認証の 401 より先に返すため）。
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

impl FromRequestParts<AppState> for Auth {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        Ok(Self(
            bearer_token(&parts.headers).and_then(|token| state.guard().verify(token)),
        ))
    }
}

/// `Authorization: Bearer <token>` のトークン部分
fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;
    use meetup_test_macros::describe;

    fn headers(value: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(AUTHORIZATION, HeaderValue::from_str(value).unwrap());
        h
    }

    describe!("認証ヘッダ", {
        test!("Bearer 形式のトークンだけを取り出す", {
            assert_eq!(bearer_token(&headers("Bearer abc")), Some("abc"));
            assert_eq!(bearer_token(&headers("abc")), None);
            assert_eq!(bearer_token(&headers("Basic abc")), None);
            assert_eq!(bearer_token(&HeaderMap::new()), None);
        });

        test!("未認証で認証必須にすると 401 になる", {
            let error = Auth(None).authenticated().unwrap_err();
            assert_eq!(error.status, axum::http::StatusCode::UNAUTHORIZED);
            assert_eq!(
                Auth(Some(AccountId::new("a"))).authenticated().unwrap(),
                AccountId::new("a")
            );
        });
    });
}
