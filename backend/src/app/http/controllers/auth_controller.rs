use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde_json::{Value, json};

use super::new_id;
use crate::app::exceptions::{ApiError, ApiResult};
use crate::app::http::middleware::Auth;
use crate::app::http::requests::{LoginRequest, RegisterRequest};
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
pub async fn register(
    State(state): State<AppState>,
    request: RegisterRequest,
) -> ApiResult<(StatusCode, Json<Value>)> {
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
    Ok((StatusCode::CREATED, Json(token_response(&state, &account)?)))
}

/// POST /auth/login - ログイン
pub async fn login(State(state): State<AppState>, request: LoginRequest) -> ApiResult<Json<Value>> {
    let account = AttemptLogin {
        accounts: &state.accounts(),
        hasher: state.hasher(),
    }
    .execute(&request.email, request.password)
    .await?;
    Ok(Json(token_response(&state, &account)?))
}

/// GET /auth/me - 現在のアカウント
pub async fn me(State(state): State<AppState>, auth: Auth) -> ApiResult<Json<Value>> {
    let account_id = auth.authenticated()?;
    let account = GetAccount {
        accounts: &state.accounts(),
    }
    .execute(&account_id)
    .await?;
    Ok(Json(json!({ "account": AccountResource::from(&account) })))
}
