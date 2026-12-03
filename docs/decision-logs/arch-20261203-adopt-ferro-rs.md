# backend の HTTP 基盤を axum から ferro-rs に載せ替える

日付: 2026-12-03
種類: arch
ステータス: 承認済み

## コンテキスト

[laravel-style-ddd-layout](arch-20261203-laravel-style-ddd-layout.md) では、Laravel 風の Rust クレートを成熟度の理由で採用せず、axum の上に Laravel の構成を自前で載せた。
その後、ユーザーから「Laravel rust を使う」ことの確認を受け、最も Laravel に近い [ferro-rs](https://crates.io/crates/ferro-rs)（0.3.10）を採用することになった。

ferro-rs 0.3.10 のソースを読み、使い捨てのクレートで動作を確かめたところ、次のことが分かった。

- ルーター（`get!` / `post!` / `group!`）・`Request` / `HttpResponse`・`Middleware` trait はアプリのインスタンスごとに持てる
- 組み込みの `Server` は、待ち受けポートを外から渡せず（E2E の空きポート 0 が使えない）、停止もできない。起動時に Redis を試し、プロセス共通のサービスコンテナにキャッシュを登録し、認証なしの `/_ferro/*` デバッグ用エンドポイントと `./public` 固定の静的配信を足す
- `Cache` / `Throttle` / `Auth`（セッション）/ `DB` / `App` はプロセス共通のグローバル状態を使う。テストごとに独立したアプリを並列に動かせない
- ルート単位のミドルウェアはパスで引かれ、同じパスの別メソッドにもかかる
- 405 / 413 / 415 が無く（メソッド不一致は 404、ボディは上限なしで読む）、壊れた JSON は詳細付きの 500 になる
- `testing::TestClient` はルーターを呼ばない未実装のスタブで、`Request` は hyper の `Incoming` からしか作れない（axum の `oneshot` 相当が無い）
- `FormRequest` の検証失敗は 422 `{ message, errors }` 固定
- sea-orm が使う sqlx は 0.8.6 で、既存の sqlx と衝突しない

## 決定

ferro-rs を「ルーター・Request / Response・ミドルウェアの土台」として採用し、グローバル状態を持つ部品は使わない。

| 役割 | 採用するもの |
|---|---|
| ルート定義 | ferro の `get!` / `post!` / `patch!` / `delete!` / `group!`（`routes/{api,web}.rs`） |
| ハンドラ | `routes::action(state, controller)` が `AppState` を閉じ込めて ferro のハンドラにする。controller は `async fn(AppState, ferro::Request) -> ApiResult<HttpResponse>` |
| ミドルウェア | ferro の `Middleware` trait（`SecurityHeaders` / `ThrottleRequests` / `SetCacheHeaders` / `ServeSpa` / `EnsureJsonBody`） |
| サーバ | 自前の `app/http/kernel.rs`（`HttpKernel`。Laravel の `app/Http/Kernel.php`）。hyper で接続を受け付け、ferro の `MiddlewareChain` と `Router::match_route` で処理する |
| 検証 | 既存の FormRequest（`rules.rs`）を `requests::validated(&mut req)` で呼ぶ（400 `VALIDATION_ERROR` を維持） |
| 認証 | 既存の `JwtGuard`（ステートレスな Bearer JWT）。ferro の `Auth` はセッション前提のため使わない |
| DB | 既存の sqlx のリポジトリ。ferro の `DB`（SeaORM）は使わない |
| 使わないもの | `Server` / `Cache` / `Throttle` / `Auth` / session / `DB` / `App` コンテナ / `testing::TestClient` / ルート名（`.name()` はプロセス共通の表に書き込む） |

ferro に無い HTTP の振る舞いは `HttpKernel` とミドルウェアで補う。

- メソッド不一致は 405 + `Allow`（OPTIONS も 405。ferro は 204 を合成する）。HEAD は GET として処理してボディを捨てる
- ボディの上限は `Content-Length` で判定して 413。長さのない chunked ボディは上限を検査できないため 411 `LENGTH_REQUIRED`（axum 版は上限まで読んでいた）
- ボディの有無と長さはヘッダの文字列ではなく hyper が解析したフレーミング（`size_hint`）を `BodyLength` として渡して判定する。`Transfer-Encoding` を重ね、先頭に読めない値を置くと ferro の `header()` では見えず、ferro の `collect_body` が上限なしで読むためメモリを枯渇させられた（セキュリティレビューで検出）
- 自前の受付ループには slowloris 対策を入れる: ヘッダ読み取り 10 秒（hyper の `TokioTimer` + `header_read_timeout`）、1 リクエスト 30 秒（ミドルウェアチェーンの最内側。超過は 408 `REQUEST_TIMEOUT` でセキュリティヘッダも付く）、接続の寿命 60 秒（猶予 5 秒で graceful に閉じる。hyper には書き込みのタイムアウトが無く、応答を受け取らないクライアントや keep-alive で居座るクライアントが枠を占有し続けるのを防ぐ）、同時接続 1024 本（セマフォ）、429 は `Connection: close`、accept 失敗時は 100ms 待つ
- どのルートにも一致しなければ 404 の JSON、SPA 配信時は静的ファイル（`..` で外に出るパスは解決しない）
- ルートパラメータは ferro がデコードしないため `support/url.rs` でパーセントデコードする（不正な UTF-8 は 400）

Feature テストは `oneshot` が使えないため、`TestCase` が `HttpKernel` を 127.0.0.1 の空きポートで起動し、hyper-util のクライアントで実際の HTTP を送る。

## 検証

- Feature テスト（73 件。ferro に無い振る舞いを固定するテスト 4 件を追加）・Unit テスト（70 件）・モジュール内テスト（21 件）がすべて通過
- E2E（実ブラウザ）14 件が通過
- `cargo fmt --check` / `clippy -D warnings`（native + wasm32）が通過

## 理由と代替案

- **ferro-rs を全面的に使う案**（`Server`・SeaORM・セッション認証）: テストごとの独立したアプリ・空きポートでの E2E・停止ができず、認証なしのデバッグ用エンドポイントが公開される。DB 層を SeaORM に書き換える利点もない
- **axum のまま（前の決定）**: 機能面では十分だが、「Laravel rust を使う」というユーザーの指示を満たさない
- **ルート単位のミドルウェアで認証する案**: ferro はパスで引くため同じパスの別メソッドにもかかる。認証は従来どおり controller 内で `auth.authenticated()?` とし、検証 400 → 認証 401 の順も保つ

## 影響

- ferro-rs は pre-1.0 のため `=0.3.10` に固定する。更新時はグローバル状態・`Router::match_route`・`MiddlewareChain` の API を確認する
- ferro-rs の依存（sea-orm・redis・lettre など）が増え、初回ビルドが 1 分ほど長くなる。実行時に Redis や DB の追加は不要
- `meetup_backend::Application::create()` は axum の `Router` ではなく `HttpKernel` を返す。起動は `kernel.serve(listener, shutdown)`（`main.rs` と `e2e/src/server.rs`）
- chunked のリクエストボディは 411 になる（ブラウザの `fetch` や一般的なクライアントは JSON に `Content-Length` を付けるため実害はない）
