---
type: context
title: shared（共有カーネルと横断基盤）
description: domain/shared の共有カーネル（ID・列挙マクロ・Page・RepositoryError・EventDispatcher）と、bootstrap / config / app/http の横断基盤（HttpKernel・ferro の Middleware・例外ハンドラ・OpenAPI）
tags: [backend, shared-kernel, middleware, config]
sources:
  - backend/src/domain/shared
  - backend/src/support/time.rs
  - backend/src/support/url.rs
  - backend/src/bootstrap/app.rs
  - backend/src/config
  - backend/src/main.rs
  - backend/src/routes/web.rs
  - backend/src/app/http/kernel.rs
  - backend/src/app/http/middleware
  - backend/src/app/http/controllers/system_controller.rs
  - backend/src/app/exceptions
  - backend/src/app/providers/app_service_provider.rs
  - docs/decision-logs/arch-20261203-laravel-style-ddd-layout.md
  - docs/decision-logs/arch-20261203-adopt-ferro-rs.md
verified: ecbfc0a
---

# shared（共有カーネルと横断基盤）

旧 `backend/src/shared/` は Laravel 風構成への組み替え（[laravel-style-ddd-layout](../../decision-logs/arch-20261203-laravel-style-ddd-layout.md)）で層ごとに解体された。ドメインの共有カーネルは `domain/shared/`、HTTP の横断基盤は `app/` と `bootstrap/` / `config/`、小さな補助は `support/` にある。全体の地図は [Laravel 風構成](../patterns/laravel-style-layout.md)。

## 共有カーネル（domain/shared/ と support/）

| ファイル | 提供物 | 詳細ページ |
|---|---|---|
| `domain/shared/macros.rs` | `string_enum!`（`as_str` / `parse` / `ALL`）、`entity_id!`（ID の newtype） | [Schema-derived Types](../patterns/schema-derived-types.md) / [Branded Types](../patterns/branded-types.md) |
| `domain/shared/event_dispatcher.rs` | `EventDispatcher<E>`（`listen` / `dispatch`） | [Event Bus](../patterns/event-bus.md) |
| `domain/shared/pagination.rs` | `Page { limit, offset }`（既定 20・上限 100）、`Paginated<T> { items, total }` | [リポジトリはポート](../patterns/repository-port.md) |
| `domain/shared/repository.rs` | `RepositoryError { UniqueViolation, Unavailable }` | 同上 |
| `support/time.rs` | `to_iso` / `from_iso`（ミリ秒精度・Z 終端の ISO 8601。DB にも同形式で保存するため文字列比較が時刻順と一致） | — |
| `support/url.rs` | `percent_decode`（パス用。`+` は空白にしない。不正な UTF-8 は `None`）。ルートパラメータと SPA の静的ファイルのパス解決に使う | [FormRequest 検証](../patterns/openapi-driven-validation.md) |

`Result` 型は独自に持たず std の `Result` を使う（[Result 型](../patterns/result-type.md)）。

## HTTP の横断基盤（app/）

| 場所 | 提供物 | 詳細ページ |
|---|---|---|
| `app/exceptions/api_error.rs` | `ApiError { status, code, message }`、`ApiResult<T>`、コンストラクタ `validation` / `invalid_json` / `unauthorized` / `forbidden` / `bad_request` / `not_found` / `internal`、`impl From<ApiError> for ferro::HttpResponse`（ferro 自身の `{ "message" }` 形式のエラーは外に出さない） | [Discriminated Union Errors](../patterns/discriminated-union-errors.md) |
| `app/exceptions/handler.rs` | ドメイン / ユースケースのエラー → `ApiError` の `From` 実装（全コンテキスト分を 1 か所に） | 同上 |
| `app/http/requests/` | `FormRequest` trait・`RequestInput`・検証ルール `rules.rs` | [FormRequest 検証と手書き OpenAPI](../patterns/openapi-driven-validation.md) |
| `app/http/openapi.rs` | 手書きの OpenAPI JSON（`document()`）と `SWAGGER_UI_HTML` | 同上 |
| `app/http/kernel.rs` | `HttpKernel`（hyper の accept ループ・グローバルミドルウェア・`Router::match_route` での振り分け・405 / HEAD / fallback）と `Fallback::{NotFound, Spa}` | [Laravel 風構成](../patterns/laravel-style-layout.md) |
| `app/http/middleware/authenticate.rs` | `Auth`（`Auth::from_request(&state, &req)` で作り、`id()` / `authenticated()`。ferro の `Auth` はセッション前提のため使わない） | [auth (backend)](backend-auth.md) |
| `app/providers/app_service_provider.rs` | `AppState`（pool・`JwtGuard`・`BcryptHasher`・2 つの `EventDispatcher`。リポジトリはアクセサごとに pool から生成） | [Laravel 風構成](../patterns/laravel-style-layout.md) |
| `app/http/controllers/system_controller.rs` | `health` / `openapi_json` / `docs`（`routes/web.rs` の `/health` `/openapi.json` `/docs`） | — |

## ミドルウェア（app/http/middleware/。配線は bootstrap/app.rs の `Application::create`）

すべて ferro の `Middleware` trait の実装で、`HttpKernel` がグローバルミドルウェアとして実行する。外側から `SecurityHeaders` → `ThrottleRequests` → `SetCacheHeaders` → `ServeSpa`（SPA 配信時のみ）→ `EnsureJsonBody` → ルート。ferro のハンドラはエラーも `Err(HttpResponse)` で返すため、応答を加工するミドルウェアは `map_response` で成功・失敗の両方に同じ加工をする。

- `ThrottleRequests(Arc<RateLimiter>)`（Laravel の `throttle` 相当。ferro の Throttle は使わない）— IP ベース・固定ウィンドウ（60 秒）。バケットは `global` 300 回/分、**未ログイン到達可能な公開 GET**（`/communities`・`/communities/{id}`・`…/members`・`…/events`）の `public` 60 回/分、`POST /auth/login`・`/auth/register` の `auth` 20 回/分。超過は 429 `TOO_MANY_REQUESTS`。IPv6 は /64 単位にまとめ、バケット数が増えすぎたら掃除・新規拒否する。接続元は kernel が extensions に入れた `SocketAddr`。`ThrottleConfig.trust_proxy` が真のときだけ `X-Forwarded-For` の末尾（1 段のプロキシを信頼）を使う
- `SetCacheHeaders` — 既定 `private, no-store`。認証ヘッダなしの公開 GET の成功応答だけ `public, max-age=30, stale-while-revalidate=60`。`Vary: Authorization, Accept`
- `EnsureJsonBody` — ボディ付きリクエストは `application/json` のみ（415 `UNSUPPORTED_MEDIA_TYPE`）。`Content-Length` が `BODY_LIMIT_BYTES`（100 KiB）を超えれば読む前に 413 `PAYLOAD_TOO_LARGE`（ferro はボディを上限なしで読むため）、長さのない chunked ボディは 411 `LENGTH_REQUIRED`
- `SecurityHeaders` — `nosniff` / `X-Frame-Options: DENY` / `Referrer-Policy: no-referrer`、JSON 応答にだけ CSP
- `ServeSpa` — `with_frontend(Some(dist))` のときだけ積む。`Accept: text/html` の GET は `/docs` `/openapi.json` `/health` 以外 index.html（`no-cache`）を返し、ハッシュ付きアセットは `immutable` で長期キャッシュ。どのルートにも一致しないリクエストは kernel の fallback が `serve_static`（静的ファイル → なければ index.html。GET 以外は 405）
- SPA を配信しない構成の fallback は 404 `NOT_FOUND` の JSON。メソッド不一致は kernel が 405 `METHOD_NOT_ALLOWED` + `Allow`（GET があれば HEAD も。OPTIONS も 405）。axum 時代の `normalize_error_responses`（フレームワーク標準の本文なしエラーを `{ code, message }` に揃える）は、エラーをすべて `ApiError` で作るようになったため削除した
- ferro 組み込みの `/_ferro/*`（認証なしのデバッグ用エンドポイント）は ferro の `Server` を使わないため存在しない（`http_test` で確認）
- 認可（OWNER / ADMIN）はミドルウェアではなく `app/policies/community_policy.rs` の `CommunityPolicy::authorize_manage`（[community (backend)](backend-community.md)）

## 設定と起動（config/・main.rs）

`Config::from_env()`（`config/mod.rs`）が環境変数を起動時に一度だけ読み、型付きの値にする（テストは `Config::from_lookup` に表を渡す）。

| 変数 | 読む場所 | 既定 / 備考 |
|---|---|---|
| `JWT_SECRET` | `config/auth.rs` | 必須。未設定・空白のみ・32 バイト未満は起動拒否 |
| `DATABASE_URL` | `config/database.rs` | `file:./dev.db` |
| `PORT` | `config/app.rs` | 3000 |
| `FRONTEND_DIST` | `config/app.rs` | 指定時はビルド済み SPA を同一オリジンで配信 |
| `RATE_LIMIT_DISABLED` / `TRUST_PROXY` | `config/app.rs` の `ThrottleConfig` | `"true"` で無効 / 有効。以前は `RateLimiter::new` が `TRUST_PROXY` を直接読んでいた |

`main.rs` は `Config::from_env` → `database::connect` → `Application::configure(AppState::new(pool, secret)).with_throttle(..).with_frontend(..).create()` → `TcpListener::bind` → `kernel.serve(listener, shutdown_signal())`（Ctrl+C / SIGTERM で新しい接続の受け付けをやめる）。失敗は理由だけ表示して終了する。統合テスト・E2E は `with_throttle(ThrottleConfig::disabled())` を渡す。

## 関連

- [infrastructure](backend-infrastructure.md) — DB 接続・マイグレーション・テストの構成
