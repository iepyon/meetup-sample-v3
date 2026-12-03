---
type: domain
title: Account 集約
description: 認証の主体となるアカウント。メールは値オブジェクト Email（小文字化）で、登録時に重複を禁止
tags: [aggregate, auth]
sources:
  - backend/src/domain/account/model.rs
  - backend/src/domain/account/email.rs
  - backend/src/domain/account/password.rs
  - backend/src/application/auth/register_account.rs
  - backend/src/application/auth/attempt_login.rs
  - backend/src/app/http/requests/auth.rs
  - backend/src/app/http/requests/rules.rs
  - backend/src/infrastructure/persistence/account_repository.rs
  - backend/database/migrations/20261203000000_create_initial_tables.sql
verified: 275bb32
---

# Account 集約

認証コンテキストの集約。ログイン・JWT の主体。コードは `domain/account/`。

## フィールド（domain/account/model.rs の `Account`）

| フィールド | 型 | 制約 |
|---|---|---|
| id | `AccountId` | UUID（controller が発行） |
| name | `String` | 1〜100 文字（`RegisterRequest` の `required_string`） |
| email | `Email` | 値オブジェクト。形式検査と ASCII 小文字化（`Email::parse`）、254 文字以内 |
| password_hash | `String` | bcrypt ハッシュ済み。登録時の生パスワードは 8 文字以上・72 バイト以下（`required_new_password`） |
| created_at | `DateTime<Utc>` | — |

API レスポンスは `AccountResource`（`id` / `name` / `email` / `createdAt`。`passwordHash` はフィールドを持たない）。

## factory・遷移

- `Account::register(NewAccount) -> Account` — 失敗しない factory（`Result` を返さない）。パスワードのハッシュ化は Action `RegisterAccount` が `PasswordHasher`（実装は `BcryptHasher`、cost 10）で行い、ハッシュ済みの値を渡す
- 状態 enum・遷移メソッドはなし

## 不変条件・業務ルール

- **メールの一意性**: 重複メールでの登録は `RegisterAccountError::DuplicateEmail`（409）— 強制ポイント: Action `RegisterAccount` の `find_by_email` 事前チェック + **DB unique 制約**（マイグレーションの `email TEXT NOT NULL UNIQUE`。保存時の `RepositoryError::UniqueViolation` も `DuplicateEmail` にマップ）の二重
- **大文字小文字違いの重複を防ぐ**: `Email` が ASCII を小文字化して保持し、照合は `SqliteAccountRepository` の `lower(email) = ?`（`idx_accounts_email_lower` 式インデックス）— 強制ポイント: 値オブジェクト `Email` + リポジトリの SQL
- **ログイン失敗の情報秘匿**: `LoginError::InvalidCredentials` でメール不存在とパスワード不一致を区別せず、未登録でもダミーハッシュで同じ計算量の検証を行う — 強制ポイント: Action `AttemptLogin` + `BcryptHasher::verify(plain, None)`
- **入力形式（name 長・email 形式・パスワード長）**: 強制ポイント: FormRequest（`RegisterRequest` / `LoginRequest`）と `Email::parse`。DB 制約なし

## 関連

- [auth (backend)](../../contexts/backend-auth.md) / [Branded Types（newtype ID・Email）](../../patterns/branded-types.md) / [用語集](../glossary.md)
