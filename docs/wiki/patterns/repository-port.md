---
type: pattern
title: リポジトリはポート
description: domain の repository trait（impl Future + Send）を infrastructure/persistence の Sqlite*Repository が実装し、失敗を RepositoryError に変換する
tags: [persistence, ddd, ports-and-adapters, core-pattern]
sources:
  - backend/src/domain/shared/repository.rs
  - backend/src/domain/shared/pagination.rs
  - backend/src/domain/account/repository.rs
  - backend/src/domain/account/password.rs
  - backend/src/domain/community/repository.rs
  - backend/src/domain/event/repository.rs
  - backend/src/infrastructure/persistence/mod.rs
  - backend/src/application/mod.rs
  - backend/tests/unit/application/fakes.rs
  - docs/decision-logs/arch-20261203-laravel-style-ddd-layout.md
verified: 275bb32
---

# リポジトリはポート

ドメイン・アプリケーション層を sqlx から切り離すため、永続化を trait（ポート）にし、sqlx の実装（アダプタ）を `infrastructure` に置く。以前はリポジトリが sqlx の具体型で、UseCase が `sqlx::Error` を直接扱っていた（[laravel-style-ddd-layout](../../decision-logs/arch-20261203-laravel-style-ddd-layout.md)）。

## ポート（domain/*/repository.rs）

| trait | 主なメソッド | アダプタ（infrastructure/persistence/） |
|---|---|---|
| `AccountRepository` | `find_by_id` / `find_by_email` / `save` | `SqliteAccountRepository`（`lower(email) = ?` で照合） |
| `CommunityRepository` | `find_by_id` / `find_by_name` / `save_with_owner`（1 トランザクション）/ `paginate(&CommunityFilter, Page)` / `count_owned_by` | `SqliteCommunityRepository`（`QueryBuilder` + `push_bind`） |
| `CommunityMemberRepository` | `find_by_id` / `find_membership(community_id, account_id)` / `save` / `delete` / `paginate_listings(community_id, include_pending, Page)` | `SqliteCommunityMemberRepository` |
| `EventRepository` | `save` / `paginate_for_community(community_id, viewer, Page)` | `SqliteEventRepository` |
| `PasswordHasher`（`domain/account/password.rs`） | `hash` / `verify(plain, Option<hash>)` | `BcryptHasher`（`infrastructure/security/`） |

- メソッドは `fn ... -> impl Future<Output = Result<_, RepositoryError>> + Send`（`async fn` in trait を `Send` 付きで書いた形）。trait 自体は `Send + Sync`
- 一覧は `Page { limit, offset }`（既定 20・上限 100）を受け、`Paginated<T> { items, total }`（Laravel の `LengthAwarePaginator` 相当）を返す。`domain/shared/pagination.rs`
- メンバー一覧は集約ではなく Read モデル `MemberListing`（アカウント名を JOIN 済み）を返す

## 失敗の扱い（RepositoryError）

- `domain/shared/repository.rs` の `RepositoryError { UniqueViolation, Unavailable }`。詳細（SQL・クエリ引数）は持たない
- アダプタは `infrastructure/persistence/mod.rs` の `db_error("<操作名>")` で sqlx のエラーを変換する。一意制約違反はログせず `UniqueViolation`、それ以外は `[error] <操作名>: sqlx error kind=<種別>` だけを出して `Unavailable`
- Action 側は `application/mod.rs` の `internal_on_repository_error!` マクロで `From<RepositoryError> for XxxError`（→ `Internal`）を実装し、`?` で伝播させる。保存時の `UniqueViolation` は同時実行で事前チェックをすり抜けた重複として業務エラーに読み替える（`DuplicateEmail` / `DuplicateCommunityName` / `AlreadyMember`）

## テストでの差し替え

Action はポートをジェネリクスで受けるため、`backend/tests/unit/application/fakes.rs` の `InMemoryDatabase`（全リポジトリを 1 つで実装し、DB の一意制約も再現）を差し込んで単体テストできる。本番の結び付けは `AppState`（[Laravel 風構成](laravel-style-layout.md)）だけ。

## ルール

- SQL はバインドパラメータのみ（AGENTS.md の Security）。列挙値も `MemberStatus::Active.as_str()` などを bind する
- ドメインに `sqlx` / `SqlitePool` を持ち込まない。新しい永続化操作は trait にメソッドを足してから実装する

## 関連

- [infrastructure (backend)](../contexts/backend-infrastructure.md) / [Discriminated Union Errors](discriminated-union-errors.md)
