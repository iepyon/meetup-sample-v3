---
type: pattern
title: Laravel 風構成 + DDD の層
description: ferro-rs 上の Laravel 風ディレクトリと DDD の 4 層の対応、自前の HttpKernel、1 リクエストの流れ、新しいエンドポイントの追加手順
tags: [architecture, layering, laravel, ddd, core-pattern]
sources:
  - backend/src/lib.rs
  - backend/src/bootstrap/app.rs
  - backend/src/app/http/kernel.rs
  - backend/src/routes/mod.rs
  - backend/src/routes/api.rs
  - backend/src/app/http/controllers/mod.rs
  - backend/src/app/http/requests/mod.rs
  - backend/src/app/providers/app_service_provider.rs
  - backend/src/application/mod.rs
  - backend/src/domain/mod.rs
  - backend/src/infrastructure/mod.rs
  - docs/decision-logs/arch-20261203-laravel-style-ddd-layout.md
  - docs/decision-logs/arch-20261203-adopt-ferro-rs.md
verified: ecbfc0a
---

# Laravel 風構成 + DDD の層

backend は Laravel 風フレームワーク **ferro-rs**（`ferro` の名前で読む。0.3.10 固定）のルーター・ミドルウェア・`Request` / `HttpResponse` の上に Laravel のディレクトリ構成を載せ、DDD の層と組み合わせている。当初は axum の上に自前で載せていた（[laravel-style-ddd-layout](../../decision-logs/arch-20261203-laravel-style-ddd-layout.md)）が、ferro-rs に移行した（[adopt-ferro-rs](../../decision-logs/arch-20261203-adopt-ferro-rs.md)）。ferro の `Server`・サービスコンテナ・Auth / セッション・Cache / Throttle は使わず、HTTP カーネルとサービスコンテナ `AppState` は自前のまま（理由は下記「HTTP カーネル」）。パスと Laravel の対応表は AGENTS.md の Architecture > Backend にあるので、ここでは表に書かれていない「層のつながり方」をまとめる。

## 層と依存の向き

```
app（HTTP: controllers / requests / resources / middleware / policies / exceptions / providers）
  │
  ▼
application（Action: 1 ユースケース = 1 構造体 + execute）
  │
  ▼
domain（エンティティ・値オブジェクト・ドメインエラー・ドメインイベント・リポジトリ trait）
  ▲
  │ 実装
infrastructure（database / persistence = Sqlite*Repository / security = JwtGuard・BcryptHasher）
```

- `domain` は ferro / sqlx に依存しない（`domain/mod.rs` の方針）。永続化はポート（trait）だけを置く → [リポジトリはポート](repository-port.md)
- `application` の Action はポートを**ジェネリクス**で受ける（`CreateCommunity<'a, C: CommunityRepository>` など）。`dyn Trait` にしない理由は decision-log の「代替案」参照
- ポートに具体型（`SqliteXxxRepository` / `BcryptHasher` / `JwtGuard`）を結び付けるのは `app/providers/app_service_provider.rs` の `AppState` **だけ**（サービスコンテナ）。controller は `state.communities()` / `state.members()` / `state.hasher()` で取り出して Action に渡す
- 自動の層依存チェックは無い（[CI・品質ゲート](../infra/ci-quality-gates.md)）。コードレビューで守る

## HTTP カーネル（app/http/kernel.rs）

`bootstrap/app.rs` の `Application::configure(state).with_throttle(..).with_frontend(..).create()` は ferro の `Router` に `routes::web` / `routes::api` を登録し、グローバルミドルウェア（順序は [shared（横断基盤）](../contexts/backend-shared.md)）と合わせて **`HttpKernel`**（Laravel の `app/Http/Kernel.php` 相当）を返す。`main.rs` / テスト / E2E は `kernel.serve(listener, shutdown)` で起動する。

- 接続の受け付けは自前の hyper（http1）ループ。接続元 `SocketAddr` をリクエストの extensions に入れる（`ThrottleRequests` が読む）
- グローバルミドルウェアは `ferro::middleware::MiddlewareChain` で実行し、振り分けは `Router::match_route`
- ferro のルーターに無い振る舞いを補う: メソッド不一致は 405 + `Allow`（ferro は 404。OPTIONS も 204 を合成せず 405）、HEAD は GET として処理しボディを捨てる、どのルートにも一致しなければ `Fallback::NotFound`（404 JSON）か `Fallback::Spa`（`serve_static`）
- ferro 組み込みの `Server` を使わないのは、ポートを外から渡せず（空きポート 0 が使えない）停止もできず、グローバルなサービスコンテナ・Redis 前提のキャッシュ・認証なしの `/_ferro/*` デバッグ用エンドポイントを伴い、静的配信が `./public` 固定のため（[adopt-ferro-rs](../../decision-logs/arch-20261203-adopt-ferro-rs.md)）

## 1 リクエストの流れ

ルートは ferro のマクロ（`get!` / `post!` / `patch!` / `delete!` / `group!`）で書き、`routes::action(state, controller)` が `AppState` をハンドラに閉じ込める（ferro のハンドラは `Fn(Request)` で状態を受け取れないため）。`action` は `ApiError` を `HttpResponse` に変換する。controller の関数（`index` / `store` / `show` / `destroy` / `approve` …）は `async fn(AppState, ferro::Request) -> ApiResult<HttpResponse>` で、次の順に限る（`app/http/controllers/mod.rs` のモジュールコメント）。

1. **FormRequest**（`app/http/requests/`）— 最初に `validated::<XxxRequest>(&mut req).await?`。パス・クエリ・ボディを検証し、失敗すると 400 → [FormRequest 検証と手書き OpenAPI](openapi-driven-validation.md)
2. **認証** — `Auth::from_request(&state, &req)`（`app/http/middleware/authenticate.rs`）は拒否しない。認証必須なら `auth.authenticated()?`（401）、任意なら `auth.id()`（`Option<&AccountId>`）。検証の後に呼ぶので「検証 400 → 認証 401」の順が保たれる
3. **認可** — `CommunityPolicy { members }.authorize_manage(&community_id, &account_id)`（`app/policies/community_policy.rs`。403）
4. **Action** — `XxxAction { ports… }.execute(command)`。`Utc::now()` と ID（`new_id()` = UUID v4 を newtype で包む）は controller が作って command に入れる
5. **エラー変換** — Action のエラーは `?` で `app/exceptions/handler.rs` の `impl From<XxxError> for ApiError` を通る → [Discriminated Union Errors](discriminated-union-errors.md)
6. **Resource** — `app/http/resources/` の `Serialize` 構造体（`CommunityResource::from(&community)` など）を `respond(status, body)`（`controllers/mod.rs`）で `HttpResponse` にする。`passwordHash` のように出さない値はフィールドごと持たない

## 新しいエンドポイントを足すとき

1. `domain/<context>/` — 必要ならエンティティのメソッド（遷移・不変条件）とドメインエラー、リポジトリ trait のメソッド
2. `infrastructure/persistence/` — trait の sqlx 実装（バインドのみ、`db_error("<操作名>")` で変換）
3. `application/<context>/<動詞_目的語>.rs` — Action とユースケースのエラー enum（`internal_on_repository_error!` を付ける）
4. `app/exceptions/handler.rs` — `impl From<新エラー> for ApiError`
5. `app/http/requests/` — FormRequest 型（`impl FormRequest`）、`app/http/resources/` — 応答の型
6. `app/http/controllers/` + `routes/api.rs` — アクション関数とルート（`post!("/..", action(s, xxx_controller::store))`）
7. `app/http/openapi.rs` — 手書きの OpenAPI を同期（自動検出されない）
8. テスト — `tests/feature/<観点>_test.rs`（HTTP）と `tests/unit/`（ドメイン・Action・FormRequest）→ [infrastructure（テストの構成）](../contexts/backend-infrastructure.md)

## アンチパターン

- Action の中で `Utc::now()` / UUID を生成する、Action が `sqlx::Error` や `ApiError` を扱う
- controller が `json!` で応答を手書きする（`{ token, account }` / `{ communities, total }` のような包みは例外的に controller で組み立てているが、要素は Resource を使う）
- `AppState` 以外の場所で `SqliteXxxRepository::new` を呼ぶ（テストの偽実装に差し替えられなくなる）
- ferro の `Auth`（セッション前提）・`Cache` / `Throttle`・`App` コンテナを使う（グローバル状態でテストごとに独立したアプリが作れなくなる）。認証は `Auth::from_request`、レート制限は `ThrottleRequests`
- ドメインの遷移がユースケースのエラー型を返す（ドメインは `MembershipError` / `EventScheduleError` までにする）

## 関連

- [Result 型](result-type.md) / [Branded Types（newtype ID）](branded-types.md) / [Event Bus（EventDispatcher）](event-bus.md)
- 各コンテキスト: [auth](../contexts/backend-auth.md) / [community](../contexts/backend-community.md) / [event](../contexts/backend-event.md)
