---
type: pattern
title: Result<T, E>
description: 例外を投げず成功/失敗を型で表現する。std の Result + ドメインエラー / Action ごとのエラー enum
tags: [error-handling, core-pattern]
sources:
  - backend/src/domain/community/member.rs
  - backend/src/domain/event/model.rs
  - backend/src/application/mod.rs
  - backend/src/application/community/leave_community.rs
  - backend/src/app/exceptions/api_error.rs
  - docs/decision-logs/arch-20260419-result-type-no-throw.md
  - docs/decision-logs/arch-20261127-rewrite-in-rust.md
verified: 275bb32
---

# Result<T, E>

例外（panic）で業務エラーを表さず、成功/失敗を型で表現する。なぜ throw 禁止かは [decision-log](../../decision-logs/arch-20260419-result-type-no-throw.md) 参照。Rust 移行後は**独自の Result 型を持たず、標準の `Result<T, E>` を使う**（[rewrite-in-rust](../../decision-logs/arch-20261127-rewrite-in-rust.md)）。

## 使い方

- 失敗しうるドメインのメソッドと Action の `execute` は `Result<T, E>` を返す。分岐は `match` / `?` / `ok_or(...)` / `map_err(...)` で行う
- `E` はドメインでは `MembershipError` / `EventScheduleError`、Action では Action ごとの enum（[Discriminated Union Errors](discriminated-union-errors.md)）。Action のエラーは **`Internal` バリアント**（永続化などインフラの失敗。HTTP 500）を持つ
- リポジトリは `Result<_, RepositoryError>` を返し、`application/mod.rs` の `internal_on_repository_error!` が `From<RepositoryError>` を実装するので Action では `?` だけで `Internal` に流れる（[リポジトリはポート](repository-port.md)）
- 失敗しない関数は `Result` を返さない。例: `Account::register`（`Account`）、`Community::create`（`(Community, CommunityMember)`）、`Community::admit`（`CommunityMember`）。失敗しうる `Event::schedule` / `CommunityMember::approve` / `ensure_can_leave` / `ensure_rejectable` は `Result` を返す

## お手本

- `domain/community/member.rs` — `approve(&self) -> Result<Self, MembershipError>`、`ensure_can_leave(&self) -> Result<(), MembershipError>`
- `application/community/leave_community.rs` — `?` でリポジトリの失敗を `Internal` に、`.map_err(LeaveCommunityError::Membership)?` でドメインエラーを包んで流す

## 注意

HTTP 層の `ApiResult<T> = Result<T, ApiError>`（`app/exceptions/api_error.rs`）は controller・FormRequest・Policy の戻り値で、各エラーは `app/exceptions/handler.rs` の `From<…> for ApiError` で変換される。frontend の `api` 関数が返す `Result<T, ApiFailure>`（`frontend/src/api.rs`）は別の型で、backend とは共有されていない。
