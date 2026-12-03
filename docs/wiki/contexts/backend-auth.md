---
type: context
title: auth (backend)
description: アカウント登録・ログイン・JWT 発行と現在アカウント取得（Action は RegisterAccount / AttemptLogin / GetAccount）
tags: [backend, auth, jwt]
sources:
  - backend/src/app/http/controllers/auth_controller.rs
  - backend/src/app/http/requests/auth.rs
  - backend/src/app/http/resources/account_resource.rs
  - backend/src/app/http/middleware/authenticate.rs
  - backend/src/application/auth
  - backend/src/domain/account
  - backend/src/infrastructure/security
  - backend/src/config/auth.rs
  - docs/decision-logs/arch-20261127-rewrite-in-rust.md
  - docs/decision-logs/arch-20261203-laravel-style-ddd-layout.md
  - docs/decision-logs/arch-20261203-adopt-ferro-rs.md
verified: ecbfc0a
---

# auth (backend)

アカウント登録・ログイン・JWT 発行・現在アカウント取得を担う bounded context。ドメイン側のモジュール名は `account`（`domain/account/`）、ユースケース側は `auth`（`application/auth/`）。分割の経緯は [bounded-context-split](../../decision-logs/arch-20260406-bounded-context-split.md)、層の構成は [Laravel 風構成](../patterns/laravel-style-layout.md)。

## エンドポイント（`app/http/controllers/auth_controller.rs`、ルートは `routes/api.rs`）

| メソッド | パス | FormRequest | 認証 | 内容 |
|---|---|---|---|---|
| POST | /auth/register | `RegisterRequest` | 不要 | 登録。201 で `{token, account}` |
| POST | /auth/login | `LoginRequest` | 不要 | ログイン。200 で `{token, account}` |
| GET | /auth/me | — | `auth.authenticated()?` | 現在アカウント（`{account}`）。トークン発行後に削除されていれば 404 `ACCOUNT_NOT_FOUND` |

`account` は `AccountResource`（`id` / `name` / `email` / `createdAt`。`passwordHash` はフィールドを持たない）。`{token, account}` の包みは controller の `token_response` が組み立てる。

## 構成

- **FormRequest**（`app/http/requests/auth.rs`）: `RegisterRequest` は name 1〜100・`required_email`（`Email` 値オブジェクトに変換）・`required_new_password`（8 文字以上・72 バイト以下）。`LoginRequest` は `required_password`（1 文字以上・72 バイト以下。既存アカウントを締め出さないよう最小長を課さない）
- **Action**（`application/auth/`）
  - `RegisterAccount { accounts, hasher }.execute(RegisterAccountCommand)` — `find_by_email` で重複確認 → `hasher.hash` → `Account::register` → `save`（`UniqueViolation` も `DuplicateEmail`）
  - `AttemptLogin { accounts, hasher }.execute(&email, password)` — 未登録でも `hasher.verify(password, None)` で同じ計算量の検証を行い、応答時間で登録有無を推測させない。トークン発行は controller
  - `GetAccount { accounts }.execute(&account_id)`
- **ドメイン**（`domain/account/`）: `Account` / `AccountId` / `NewAccount`（`model.rs`）、値オブジェクト `Email`（`email.rs`）、ポート `AccountRepository` / `PasswordHasher`
- **エラー**: `RegisterAccountError { DuplicateEmail, Internal }`（409 `DUPLICATE_EMAIL`。応答にメールアドレスを含めない）、`LoginError { InvalidCredentials, Internal }`（401 `INVALID_CREDENTIALS`）、`GetAccountError { AccountNotFound, Internal }`。変換は `app/exceptions/handler.rs`

## JWT とパスワード（`infrastructure/security/`）

- `JwtGuard`（`jwt.rs`）— `issue(&AccountId)` / `verify(token) -> Option<AccountId>`。HS256、有効期限 24 時間、claims は `accountId` / `iat` / `exp`（旧実装と互換）。`AppState::new(pool, jwt_secret)` が生成し、`state.guard()` で取り出す
- 署名鍵は `config/auth.rs` の `AuthConfig::from_lookup` → `validate_jwt_secret` が起動時に検証する（未設定・空白のみ・32 バイト未満は `Config::from_env` がエラーを返し、`main.rs` が終了する。既定値へのフォールバックなし）
- `BcryptHasher`（`bcrypt_hasher.rs`）— cost 10、`spawn_blocking` で実行。該当アカウントがない検証にはダミーハッシュを使う
- `Auth`（`app/http/middleware/authenticate.rs`）— controller が FormRequest の検証後に `Auth::from_request(&state, &req)` で作り、`Authorization: Bearer <JWT>` を `JwtGuard::verify` にかける（作成時には拒否しない）。他コンテキストの認証もすべてこれを使う。ferro 組み込みの `Auth` はセッション前提のため使わない（[adopt-ferro-rs](../../decision-logs/arch-20261203-adopt-ferro-rs.md)）

## 連携・特記

- ドメインイベントの発行・購読ともに**なし**（[Event Bus](../patterns/event-bus.md) は community / event のみ発行）
- ログイン・登録は `ThrottleRequests` の `auth` バケット（IP あたり 20 回/分）でも制限される（[shared（横断基盤）](backend-shared.md)）

## 関連

- frontend 側: [auth (frontend)](frontend-auth.md)
- [Account 集約](../domain/auth/account.md)
