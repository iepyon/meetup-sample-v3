# backend を Laravel の構成 + DDD の層に組み替える（Laravel 風クレートは採用しない）

日付: 2026-12-03
種類: arch
ステータス: 一部置き換え（「1. Laravel 風の Rust フレームワークは採用しない」と HTTP 基盤の axum は [arch-20261203-adopt-ferro-rs](arch-20261203-adopt-ferro-rs.md) で ferro-rs に置き換えた。構成・DDD の層・テストの分け方はこのログのまま）

## コンテキスト

`/goal` で「Laravel rust を使うように。テストやフォルダ構成は DDD・Laravel・Rust の流儀に合わせて書き換え、プロとして徹底的にリファクタリングする」が指示された。

それまでの backend は、コンテキストごと（`auth/` `community/` `event/`）に `controller.rs` → `usecases.rs` → `models.rs` / `repository.rs` を並べる構成だった。次の問題があった。

- リポジトリが具体型（sqlx）で、UseCase が `sqlx::Error` を直接扱っていた（ドメインと UseCase が DB ドライバに依存していた）
- ドメインの遷移関数がユースケースのエラー（`LeaveCommunityError` など）を返していた
- 検証・認証・応答整形が各 controller に手続きで散らばり、応答 JSON は `json!` の手書きだった
- ID がすべて `String` で、取り違えをコンパイラが検出できなかった
- 統合テストは `call(&app, "POST", path, token, body) -> (StatusCode, Value)` の手書きヘルパーで、UseCase 単体のテストは書けなかった（リポジトリを差し替えられない）

## 決定

### 1. Laravel 風の Rust フレームワークは採用しない

crates.io の Laravel 風クレートを調べた（2026-12 時点）。

| クレート | 版 | 総ダウンロード | 所見 |
|---|---|---|---|
| ferro-rs | 0.3.10 | 約 3,900 | 独自の hyper サーバ・SeaORM・Redis が必須。pre-1.0 でマイナー版ごとに破壊的変更あり |
| ruvel | 0.19.1 | 約 500 | 0.5 系のドキュメントで認証・検証・DB 層が未実装／panic と明記 |
| rustlavel | 0.9.1 | 約 540 | 独自の HTTP/1.1 サーバ |
| kit-rs / ruskit | 0.1.x | 数百〜4,000 | 更新が止まっている |

いずれも利用実績が乏しく、採用すると axum の上に築いたミドルウェア（レート制限・セキュリティヘッダ・SPA 配信・ボディ上限）、sqlx のバインドパラメータ規約、`oneshot` による高速な統合テストを捨てることになる。本番の認証・認可を未成熟なフレームワークに載せ替えるリスクに見合わない。

### 2. axum の上に Laravel の構成と流儀を載せ、DDD の層と組み合わせる

| 新しい場所 | Laravel の対応 |
|---|---|
| `bootstrap/app.rs` の `Application::configure(..).with_throttle(..).with_frontend(..).create()` | `bootstrap/app.php`（Laravel 11 のビルダー） |
| `config/`（`Config::from_env` / `from_lookup`） | `config/*.php` + `.env` |
| `routes/api.rs` / `web.rs` | `routes/api.php` / `web.php` |
| `app/http/controllers/*_controller.rs`（`index` / `store` / `show` / `destroy`） | リソースコントローラー |
| `app/http/requests/`（`FormRequest` trait + extractor） | FormRequest |
| `app/http/resources/`（`Serialize` 構造体） | JsonResource（`$this->when()` は `skip_serializing_if`） |
| `app/http/middleware/` + `Auth` extractor | ミドルウェア / `Auth` ファサード |
| `app/policies/community_policy.rs` | Policy / `Gate::authorize` |
| `app/exceptions/handler.rs` | 例外ハンドラの `render` |
| `app/providers/app_service_provider.rs`（`AppState`） | サービスコンテナのバインディング |
| `application/<context>/<動詞_目的語>.rs` | Action クラス（Laravel DDD） |
| `domain/<context>/` | Domain（エンティティ・値オブジェクト・イベント・リポジトリ trait） |
| `infrastructure/{database,persistence,security}` | Eloquent 実装・`Hash`・認証ガード |
| `database/migrations/*.sql`（`sqlx::migrate!`） | `database/migrations` + `php artisan migrate` |
| `tests/feature/` / `tests/unit/` / `tests/support/` | `tests/Feature` / `tests/Unit` / `TestCase`・`TestResponse`・Factory |

あわせて次を行った。

- **リポジトリをポートにした**: `domain/*/repository.rs` の trait（`-> impl Future + Send`）を `infrastructure/persistence` の `SqliteXxxRepository` が実装する。sqlx のエラーは `RepositoryError { UniqueViolation, Unavailable }` に変換し、ログには操作名と種別だけを出す
- **ドメインエラーとユースケースエラーを分けた**: 集約の不変条件は `MembershipError` / `EventScheduleError`、ユースケースは `JoinCommunityError` などで、前者を `Membership(..)` / `Schedule(..)` として包む。HTTP への変換は 1 か所（`handler.rs`）
- **newtype ID と値オブジェクト**: `AccountId` / `CommunityId` / `MemberId` / `EventId`（`entity_id!`）、`Email`（小文字化と形式検査）
- **ファクトリ・遷移を集約のメソッドにした**: `Community::create` / `community.admit()` / `member.approve()` / `Event::schedule` など
- **スキーマを sqlx のマイグレーションにした**: `CREATE TABLE IF NOT EXISTS` の同じ SQL を最初のマイグレーションにしたため、既存の開発 DB にもそのまま適用できる

HTTP の振る舞い（ステータス・エラーコードと文言・JSON の形・400 → 401 → 403 の順・可視性・レート制限・ヘッダ）は変えていない。

## 検証

- 既存の統合テスト（旧 `tests/api` の 65 件）を Feature テストに 1 対 1 で書き換え、テスト名と検証内容を保ったまま全件通過
- Unit テストを新設（ドメイン・Action をインメモリの偽リポジトリで・FormRequest・設定）。backend のテストは 111 件から 159 件になった（検証→認証の順序・ルートパラメータ名と文言の結合・ハッシュ検証失敗の 500 を固定するテストを含む）
- `cargo fmt --check` / `clippy -D warnings`（native + wasm32）/ `cargo test --workspace` 189 件 / E2E（実ブラウザ）14 件がすべて通過

## 理由と代替案

- **Laravel 風クレートの採用**: 上記のとおり成熟度とリスクで不採用。名前と構成の対応表を本ログと AGENTS.md に置き、Laravel を知る開発者が迷わないことを優先した
- **リポジトリを `dyn Trait` にする案**: `async fn` を含む trait はそのままでは dyn 互換でなく、`async-trait` で Box 化すると割り当てが増える。Action はジェネリクスで受け、具体型の決定はサービスコンテナ（`AppState`）だけに置いた
- **Laravel どおり認証（401）を検証（422）より先にする案**: 既存の API 仕様とフロントエンド・E2E が「検証 400 → 認証 401」に依存しているため、`Auth` extractor は拒否せず controller 内で 401 を返す形にして順序を保った。ステータスも 422 にせず 400 `VALIDATION_ERROR` を維持した

## 影響

- `meetup_backend::{create_app, create_app_with_frontend, infrastructure::connect}` は廃止。`Application::configure(..)` と `infrastructure::database::connect` を使う（`e2e/src/server.rs` は更新済み）
- スキーマ変更は `backend/database/migrations/` に新しいファイルを足す。適用済みのファイルを編集するとチェックサム不一致で起動に失敗する
- `TRUST_PROXY` / `RATE_LIMIT_DISABLED` などの環境変数は `config/` で一度だけ読む（以前は `RateLimiter::new` が `TRUST_PROXY` を直接読んでいた）
- `sqlx::migrate!` は stable ではマイグレーションの追加を検知しないため、`backend/build.rs` が `database/migrations` の変更で再ビルドさせる
- 意図した挙動差分（API の status / code は不変）:
  - `FRONTEND_DIST=""`（空文字）は「SPA を配信しない」として扱う（旧実装は空パスの `ServeDir` を作っていた）
  - 応答 JSON のキーの並びは Resource 構造体のフィールド順になった（旧実装の `json!` はアルファベット順）。意味は同じ
