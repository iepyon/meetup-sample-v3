use ferro::{HttpResponse, Request};
use http::StatusCode;
use serde_json::{Value, json};

use super::{new_id, respond};
use crate::app::exceptions::{ApiError, ApiResult};
use crate::app::http::middleware::Auth;
use crate::app::http::requests::{LoginRequest, RegisterRequest, validated};
use crate::app::http::resources::AccountResource;
use crate::app::providers::AppState;
use crate::application::auth::{AttemptLogin, GetAccount, RegisterAccount, RegisterAccountCommand};
use crate::domain::account::{Account, AccountId};

/// 応答 `{ token, account }`
fn token_response(state: &AppState, account: &Account) -> ApiResult<Value> {
    let token = state
        .guard()
        .issue(&account.id)
        .map_err(|_| ApiError::internal())?;
    Ok(json!({ "token": token, "account": AccountResource::from(account) }))
}

/// POST /auth/register - アカウント登録
pub async fn register(state: AppState, mut req: Request) -> ApiResult<HttpResponse> {
    let request: RegisterRequest = validated(&mut req).await?;
    let account = RegisterAccount {
        accounts: &state.accounts(),
        hasher: state.hasher(),
    }
    .execute(RegisterAccountCommand {
        id: AccountId::new(new_id()),
        name: request.name,
        email: request.email,
        password: request.password,
        now: chrono::Utc::now(),
    })
    .await?;
    respond(StatusCode::CREATED, token_response(&state, &account)?)
}

/// POST /auth/login - ログイン
pub async fn login(state: AppState, mut req: Request) -> ApiResult<HttpResponse> {
    let request: LoginRequest = validated(&mut req).await?;
    let account = AttemptLogin {
        accounts: &state.accounts(),
        hasher: state.hasher(),
    }
    .execute(&request.email, request.password)
    .await?;
    respond(StatusCode::OK, token_response(&state, &account)?)
}

/// GET /auth/me - 現在のアカウント
pub async fn me(state: AppState, req: Request) -> ApiResult<HttpResponse> {
    let auth = Auth::from_request(&state, &req);
    let account_id = auth.authenticated()?;
    let account = GetAccount {
        accounts: &state.accounts(),
    }
    .execute(&account_id)
    .await?;
    respond(
        StatusCode::OK,
        json!({ "account": AccountResource::from(&account) }),
    )
}
