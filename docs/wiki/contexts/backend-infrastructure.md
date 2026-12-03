---
type: context
title: infrastructure (backend)
description: ポートのアダプタ（database = 接続と sqlx::migrate! / persistence = Sqlite*Repository / security = JwtGuard・BcryptHasher）とテストの構成（feature / unit / support。TestCase は空きポートで HttpKernel を起動）
tags: [backend, sqlx, sqlite, migration, testing]
sources:
  - backend/src/infrastructure
  - backend/database/migrations/20261203000000_create_initial_tables.sql
  - backend/src/config/database.rs
  - backend/tests/feature/main.rs
  - backend/tests/unit/main.rs
  - backend/tests/support/mod.rs
  - backend/tests/support/test_case.rs
  - backend/tests/support/test_response.rs
  - backend/tests/support/factories.rs
  - backend/tests/unit/application/fakes.rs
  - docs/decision-logs/arch-20261127-rewrite-in-rust.md
  - docs/decision-logs/arch-20261203-laravel-style-ddd-layout.md
  - docs/decision-logs/arch-20261203-adopt-ferro-rs.md
verified: ecbfc0a
---

# infrastructure (backend)

ドメインのポートを実装するアダプタ層（`backend/src/infrastructure/`）。3 つのサブモジュールに分かれる。リポジトリの trait 側は [リポジトリはポート](../patterns/repository-port.md)。

| モジュール | 中身 |
|---|---|
| `database` | `connect(database_url)` / `migrate(pool)`。SQLite 接続とマイグレーション |
| `persistence` | `SqliteAccountRepository` / `SqliteCommunityRepository` / `SqliteCommunityMemberRepository` / `SqliteEventRepository` と `db_error` |
| `security` | `JwtGuard`（`jwt.rs`）/ `BcryptHasher`（`bcrypt_hasher.rs`）→ [auth (backend)](backend-auth.md) |

## 接続（infrastructure/database/mod.rs）

- `connect(database_url)` — `file:./dev.db` / `sqlite:...` / 素のパス / `:memory:` を `normalize_url` でそろえ、`create_if_missing(true)`・`foreign_keys(true)` で接続する。最大接続数は 5、**インメモリ DB は接続ごとに別 DB になるため 1 接続に固定**し、`idle_timeout` / `max_lifetime` を無効化して接続の再作成で DB が消えないようにする
- 接続後に `migrate` を必ず実行する
- 接続先は `config/database.rs` の `DatabaseConfig.url`（`DATABASE_URL`、既定 `file:./dev.db`）。`main.rs` が `database::connect(&config.database.url)` を呼ぶ

## マイグレーション（backend/database/migrations/）

- `sqlx::migrate!("./database/migrations")` でビルド時に埋め込み（`static MIGRATOR`）、起動時に**未適用のものだけ**を適用する（Laravel の `php artisan migrate` 相当）
- 最初のマイグレーション `20261203000000_create_initial_tables.sql` は旧 `schema.sql` と同じ SQL（`CREATE TABLE IF NOT EXISTS`）なので、既存の開発 DB にもそのまま適用できる
- `accounts` / `communities` / `community_members` / `events` の 4 テーブル。列挙値は `CHECK` 制約、ID は UUID の TEXT、日時は ISO 8601 の TEXT（`support/time.rs`）。インデックスは `lower(email)` の式インデックス、`community_members (account_id)` / `(community_id, status, created_at)`、`events (community_id, status)`
- **スキーマ変更は新しいマイグレーションファイルを足す**。適用済みのファイルを編集するとチェックサム不一致で起動に失敗する（[laravel-style-ddd-layout](../../decision-logs/arch-20261203-laravel-style-ddd-layout.md) の「影響」）

## テスト（backend/tests/）

Laravel の `tests/Feature` / `tests/Unit` / `Tests\TestCase` に合わせた 3 ディレクトリ。テスト名の付け方は `docs/conventions/testing.md`。

- **`feature/`**（1 バイナリ `--test feature`）— HTTP テスト。観点ごとに `auth_test.rs` / `community_test.rs` / `member_test.rs` / `member_review_test.rs` / `member_list_test.rs` / `event_test.rs` / `http_test.rs`（404・405 + `Allow`・OPTIONS の 405・HEAD・413・411・415・`/_ferro/*` 非公開・セキュリティヘッダ・OpenAPI）/ `rate_limit_test.rs` / `spa_test.rs`。旧 `tests/api` の 65 件を 1 対 1 で書き換えたもの
- **`unit/`**（1 バイナリ `--test unit`）— HTTP を通さない公開 API のテスト: `domain/`（集約・値オブジェクト）、`application/`（Action を `fakes.rs` の `InMemoryDatabase` で）、`http/`（`rules_test.rs` / `form_request_test.rs`）、`config_test.rs`
- **`support/`**（両バイナリが `#[path = "../support/mod.rs"]` で読む）
  - `TestCase` — `database::connect("sqlite::memory:")` と `Application::configure(..).create()` でテストごとに独立した `HttpKernel` を作り、`127.0.0.1:0`（空きポート）で `kernel.serve(listener, oneshot 受信)` を起動して hyper-util のクライアントで実際の HTTP を送る（ferro にはルーターを直接呼ぶ axum の `oneshot` 相当が無いため。`TestCase` の drop で停止）。ボディ型は `Body = http_body_util::Full<Bytes>`。`new()` はレート制限なし、`build(|app| ..)` で組み立てを差し替える。`get_json` / `post_json` / `post` / `patch` / `delete`、`acting_as(&user)` / `request().with_header(..)` / `request().call(method, uri, body)`（HEAD・OPTIONS など任意メソッド）の `PendingRequest`、生のリクエストは `send(req)`
  - `TestResponse` — `assert_status` / `assert_created` / `assert_error(status, code)` / `assert_validation_error` / `assert_json_path` / `assert_json_missing` / `assert_json_count` / `assert_header` など
  - ファクトリ（`factories.rs`）— `TestCase::create_user` / `community(name).private().create(&owner)` / `join` / `promote_to_admin`、`event_payload`
- 非公開関数のテストは各モジュールの `#[cfg(test)]` に置く: `infrastructure/database/mod.rs`、`infrastructure/security/jwt.rs`（`jwt/tests.rs`）、`config/auth.rs`、`app/http/middleware/` の `throttle_requests.rs`（`throttle_requests/tests.rs`）/ `set_cache_headers.rs` / `serve_spa.rs` / `authenticate.rs`

## ルール

- SQL は `sqlx::query` / `QueryBuilder` で書き、値は**必ず `bind` / `push_bind`**。文字列連結で値を埋め込まない
- sqlx のエラーは `db_error("<操作名>")` で `RepositoryError` に変換し、ログには操作名と種別だけを出す（エラーメッセージはクエリ引数を含み得る）。応答は `handler.rs` 経由で `INTERNAL_ERROR` のみ

## 関連

- [Docker 開発環境](../infra/docker-dev.md) — 実行環境側の構成
- [Laravel 風構成](../patterns/laravel-style-layout.md)
