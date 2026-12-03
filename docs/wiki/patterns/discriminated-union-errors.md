---
type: pattern
title: Discriminated Union Errors
description: 集約の不変条件はドメインエラー（MembershipError / EventScheduleError）、ユースケースの失敗は Action ごとの enum で表し、app/exceptions/handler.rs の From<…> for ApiError で HTTP に変換する
tags: [error-handling, core-pattern]
sources:
  - backend/src/app/exceptions/api_error.rs
  - backend/src/app/exceptions/handler.rs
  - backend/src/domain/community/errors.rs
  - backend/src/domain/event/errors.rs
  - backend/src/application/mod.rs
  - backend/src/application/community/leave_community.rs
  - docs/decision-logs/arch-20261127-rewrite-in-rust.md
  - docs/decision-logs/arch-20261203-laravel-style-ddd-layout.md
verified: ecbfc0a
---

# Discriminated Union Errors

エラーを判別可能な `enum`（Rust の代数的データ型）で表現し、HTTP への変換を `app/exceptions/handler.rs` の 1 か所に集約する。[Result 型](result-type.md) の `E` に入る型。

## 2 段のエラー

| 段 | 定義場所 | 例 |
|---|---|---|
| **ドメインエラー**（集約の不変条件違反） | `domain/community/errors.rs` / `domain/event/errors.rs` | `MembershipError { OwnerCannotLeave, AlreadyActive, CannotRejectOwner, NotPending }`、`EventScheduleError { StartsInPast, EndsBeforeStart }` |
| **ユースケースエラー**（Action の失敗） | `application/<context>/<action>.rs` に Action と同居 | `JoinCommunityError { CommunityNotFound, AlreadyMember, Internal }`、`LeaveCommunityError { CommunityNotFound, MemberNotFound, Membership(MembershipError), Internal }`、`CreateEventError { CommunityNotFound, Schedule(EventScheduleError), Internal }` |

- ドメインのメソッド（`member.approve()` / `member.ensure_can_leave()` / `Event::schedule`）はドメインエラーだけを返し、Action が `.map_err(LeaveCommunityError::Membership)` のように**包む**。以前はドメインの遷移関数がユースケースのエラー（`LeaveCommunityError::OwnerCannotLeave` など）を直接返していた（[laravel-style-ddd-layout](../../decision-logs/arch-20261203-laravel-style-ddd-layout.md)）
- すべてのユースケースエラーは `Internal` を持ち、`application/mod.rs` の `internal_on_repository_error!` で `From<RepositoryError>` を実装する（`?` で伝播。[リポジトリはポート](repository-port.md)）
- 承認・拒否は同じ失敗の分類なので `application/community/review.rs` の `ReviewMemberError` 1 つを共有する（`ApproveMemberError` / `RejectMemberError` はその型エイリアス）。`ListEventsError` も `GetCommunityError` の型エイリアス。HTTP 層からポートを直接呼んだときの `RepositoryError` は `From<RepositoryError> for ApiError` で常に 500

## HTTP へのマッピング（app/exceptions/handler.rs）

`impl From<XxxError> for ApiError` を全コンテキスト分ここに置く（Laravel の例外ハンドラの `render` 相当）。controller は Action の `Result` に `?` を付けるだけで、`ApiError`（`app/exceptions/api_error.rs`）を `routes::action` が `impl From<ApiError> for ferro::HttpResponse` で `{ "code": "...", "message": "..." }` の応答にする（ferro のハンドラは `Result<HttpResponse, HttpResponse>` を返す）。包んだドメインエラーは `LeaveCommunityError::Membership(e) => e.into()` のように `From<MembershipError>` / `From<EventScheduleError>` へ委譲する。

- `match` に **`_` 節を書かない** — バリアント追加漏れをコンパイルエラーにする
- ドメインエラー → 422: `OWNER_CANNOT_LEAVE` / `MEMBER_ALREADY_ACTIVE` / `CANNOT_REJECT_OWNER` / `MEMBER_NOT_PENDING` / `EVENT_DATE_IN_PAST` / `EVENT_END_BEFORE_START`
- ユースケースエラー: 409 `DUPLICATE_COMMUNITY_NAME` / `ALREADY_MEMBER` / `DUPLICATE_EMAIL`、422 `TOO_MANY_COMMUNITIES`、404 `COMMUNITY_NOT_FOUND` / `MEMBER_NOT_FOUND` / `ACCOUNT_NOT_FOUND`、401 `INVALID_CREDENTIALS`
- `ApiError` のコンストラクタ由来: 400 `VALIDATION_ERROR` / `INVALID_JSON`、401 `UNAUTHORIZED`、403 `FORBIDDEN`、404 `NOT_FOUND`、500 `INTERNAL_ERROR`。ミドルウェア由来: 400 `BAD_REQUEST`、405 `METHOD_NOT_ALLOWED`、413 `PAYLOAD_TOO_LARGE`、415 `UNSUPPORTED_MEDIA_TYPE`、429 `TOO_MANY_REQUESTS`

## ルール

- `Internal` は 500 にマップし詳細を返さない。sqlx のエラーはアダプタの `db_error` が操作名と種別だけをログする
- message にスタックトレースやクエリ引数を含めない（セキュリティ要件）。重複メールの応答にもメールアドレスを含めない
- 文字列や panic でエラーを表現しない。Policy・FormRequest は `ApiError` を直接返してよい（HTTP 層のため）
