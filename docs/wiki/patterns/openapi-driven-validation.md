---
type: pattern
title: FormRequest 検証と手書き OpenAPI
description: app/http/requests の FormRequest（1 ルート = 1 型。ルールは rules.rs、違反は 400 VALIDATION_ERROR）と app/http/openapi.rs の手書き OpenAPI JSON
tags: [validation, api, core-pattern]
sources:
  - backend/src/app/http/requests/mod.rs
  - backend/src/app/http/requests/input.rs
  - backend/src/app/http/requests/rules.rs
  - backend/src/app/http/requests/auth.rs
  - backend/src/app/http/requests/community.rs
  - backend/src/app/http/requests/event.rs
  - backend/src/app/http/openapi.rs
  - backend/src/routes/api.rs
  - backend/src/support/url.rs
  - docs/decision-logs/arch-20260419-validation-in-controllers.md
  - docs/decision-logs/arch-20261127-rewrite-in-rust.md
  - docs/decision-logs/arch-20261203-laravel-style-ddd-layout.md
  - docs/decision-logs/arch-20261203-adopt-ferro-rs.md
verified: ecbfc0a
---

# FormRequest 検証と手書き OpenAPI

TypeScript 実装は Zod スキーマから OpenAPI を生成し `express-openapi-validator` で全リクエストを検証していた。Rust 版はどちらも無く、**検証は FormRequest（`app/http/requests/`）、OpenAPI は `app/http/openapi.rs` の手書き JSON**。Rust 移行直後は各 controller の先頭で `shared/validation.rs` の関数を手続きで呼んでいたが、Laravel 風構成で FormRequest に宣言的にまとめた（[laravel-style-ddd-layout](../../decision-logs/arch-20261203-laravel-style-ddd-layout.md)）。検証を HTTP 層に置く方針は [validation-in-controllers](../../decision-logs/arch-20260419-validation-in-controllers.md) のとおり。

## FormRequest（app/http/requests/mod.rs）

- `trait FormRequest { const HAS_BODY: bool; fn validate(input: &RequestInput) -> ApiResult<Self>; }` と `async fn validated<T: FormRequest>(req: &mut ferro::Request) -> ApiResult<T>`。axum 時代は `form_request!(..)` マクロで型ごとに `FromRequest` を実装していたが、ferro 移行（[adopt-ferro-rs](../../decision-logs/arch-20261203-adopt-ferro-rs.md)）で `validated` 関数に置き換えた
- 1 ルート = 1 型: `RegisterRequest` / `LoginRequest`（auth.rs）、`StoreCommunityRequest` / `IndexCommunityRequest` / `CommunityRequest` / `MemberRequest` / `IndexMemberRequest`（community.rs）、`StoreEventRequest` / `IndexEventRequest`（event.rs）
- controller の**最初**に `let request: XxxRequest = validated(&mut req).await?;` を呼ぶ。その後で `Auth::from_request` → `auth.authenticated()?` を呼ぶので、検証の 400 は認証の 401 より必ず先に返る（`http_test` の「未認証でも不正なボディは 401 より先に 400 になる」）
- 検証済みの値は型付きで渡る（`CommunityId` / `Email` / `CommunityCategory` / `Page` / `DateTime<Utc>`）。`HAS_BODY = false` の型はボディを読まない

## 入力とルール

- `RequestInput`（`input.rs`）— ルートパラメータ・クエリ文字列・ボディを保持。`RequestInput::extract(&mut Request, has_body)` が ferro のリクエストから取り出す（`Request` は消費しない。後で `Auth` がヘッダを読むため）。ferro はルートパラメータをデコードしないので `support/url.rs` の `percent_decode` でデコードし、不正な UTF-8（`%FF` など）は 400 `BAD_REQUEST`。`uuid_param(name)`、`query()`（デコード不能は 400 `BAD_REQUEST`）、`page()`、`json()`
- `rules.rs` — `json_object`（空・非 JSON は 400 `INVALID_JSON`、オブジェクト以外は `VALIDATION_ERROR`）、`required_string` / `optional_nullable_string` / `required_email`（`Email::parse`）/ `required_password`・`required_new_password`（8 文字以上・72 バイト以下 = `BCRYPT_MAX_BYTES`）/ `required_enum` / `required_int` / `required_datetime`、`uuid_param`、`page_params`（`limit` 0〜100・既定 20、`offset` 0 以上・既定 0）
- 違反は 400 `VALIDATION_ERROR`。message は旧 validator に近い形式（例: `request/body/name must NOT have more than 100 characters`、`request/params/id ...`）。ルートパラメータ名（`{id}` / `{memberId}`）が message と OpenAPI のパラメータ名を兼ねる（`routes/mod.rs`）
- ステータスは Laravel の 422 ではなく 400 を維持している（既存 API・フロントエンド・E2E が依存）
- テストは `tests/unit/http/rules_test.rs` / `form_request_test.rs`（`RequestInput::new` で直接組み立てる）

## OpenAPI（app/http/openapi.rs）

- `document()` が `serde_json::json!` で OpenAPI 3.0.3 の JSON を組み立て、`GET /openapi.json`（`system_controller::openapi_json`）が返す。`GET /docs` は Swagger UI の HTML（`SWAGGER_UI_HTML`）
- ルート定義（`routes/api.rs`）・FormRequest・OpenAPI はそれぞれ**独立**。**エンドポイントや制約を変えるときは 3 箇所を手で同期する**必要があり、自動では検出されない
- `openapi.rs` が検証に使われることはない（ドキュメント専用）

## 関連

- [Schema-derived types](schema-derived-types.md) — 列挙値の許容リスト `ALL` を検証に使う
- [Laravel 風構成](laravel-style-layout.md) — controller の処理順
