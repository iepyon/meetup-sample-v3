# AGENTS.md

Meetup community management full-stack application (Rust: ferro-rs + sqlx + SQLite backend, Leptos (CSR / WebAssembly) frontend)

## Commands

**コンテナランタイム**: ローカル開発は **Docker / Docker Compose**（`./scripts/docker-dev.sh`）の単一経路（Intel / Apple Silicon 両対応）。**コマンドの詳細・レシピ・worktree 運用は [`docs/docker-usage.md`](docs/docker-usage.md) を参照する**（Docker 一本化の経緯は `docs/decision-logs/arch-20260703-revert-to-docker-as-primary.md` および `docs/decision-logs/arch-20260703-remove-apple-container-fallback.md`、Rust 全面移行の経緯は `docs/decision-logs/arch-20261127-rewrite-in-rust.md`）。

**実行経路**: ホストからは必ず `./scripts/docker-dev.sh` 経由（下記 alias）。コンテナ内（`/.dockerenv` が存在する）ではラッパー不要で `cargo test --workspace` のように直接実行する。

```bash
alias d="./scripts/docker-dev.sh"

d up                       # コンテナ起動（初回は d build → d up → d install）
d install                  # cargo fetch + lefthook install（git pre-commit の有効化）
d dev                      # backend(3000) + frontend(5173, trunk serve) の dev サーバ起動
d test                     # cargo test --workspace（backend 単体・HTTP 統合 + frontend 純粋関数）
d e2e                      # E2E テスト（trunk build → cargo test -p meetup-e2e -- --ignored。ヘッドレス Chromium）
d lint                     # cargo clippy -D warnings（d lint backend / frontend で対象を絞れる）
d typecheck                # cargo check（frontend は wasm32 ターゲット）
d review                   # fmt --check + clippy + test の総合確認
d shell                    # コンテナ内シェル
d down                     # コンテナ停止・削除
d bash -c "<任意コマンド>"   # catch-all（レシピ集は docs/docker-usage.md §4.5）
```

worktree で main と同時に起動する場合は `./scripts/docker-worktree.sh <name> <command>`（`docs/docker-usage.md` §6）。

## General Rules

- 削除・リファクタリングを依頼された場合、指定されたファイル/ディレクトリのみを対象とする。関連ファイルや参照の削除は明示的に依頼されない限り行わない
- **ホスト実行時**: コンテナ CLI を直接使わず、必ず `./scripts/docker-dev.sh` ラッパー経由でコマンドを実行する
- **コンテナ内実行時**: ラッパーは不要。`cargo test --workspace` のように直接実行する
- シェルスクリプトは macOS/zsh 互換にする。GNU 固有フラグ (`grep -P`)、bash 固有機能 (連想配列) は使用禁止。POSIX 互換または zsh 互換の代替を使う

## Git Conventions

- コミットメッセージは日本語で記述し、Conventional Commits prefix を使用する

## Architecture

コードベース・ドメイン知識の詳細地図は `docs/wiki/index.md`（LLM 保守の Wiki。運用ルールは `docs/wiki/SCHEMA.md`、操作は `/wiki` スキル）。

Cargo workspace: `backend/`（ferro-rs API）, `frontend/`（Leptos SPA）, `e2e/`（ブラウザ E2E）, `test-macros/`（テスト名を文字列で書く `describe!` / `test!`。全テストで使う）。npm は使わない（Node は Docker イメージ内の Claude Code CLI 用のみ）。

### Backend

**Laravel の構成 + DDD の層**（Laravel 風 Rust フレームワーク [ferro-rs](https://crates.io/crates/ferro-rs) のルーター・`Request` / `HttpResponse`・ミドルウェアを使い、足りない HTTP の振る舞いは自前の `HttpKernel` で補う。採用範囲は [decision-log](docs/decision-logs/arch-20261203-adopt-ferro-rs.md)、構成の経緯は [decision-log](docs/decision-logs/arch-20261203-laravel-style-ddd-layout.md)）。依存の向きは `app`（HTTP）→ `application` → `domain` ← `infrastructure`。

| パス | Laravel の対応 | 役割 |
|---|---|---|
| `backend/src/bootstrap/app.rs` | `bootstrap/app.php` | `Application::configure(state).with_throttle(..).with_frontend(..).create()` でルートとミドルウェアを組み立てる |
| `backend/src/config/` | `config/*.php` / `.env` | 環境変数を型付きの `Config` にする（`JWT_SECRET` の検証もここ） |
| `backend/src/routes/{api,web}.rs` | `routes/api.php` / `web.php` | ferro の `get!` / `post!` / `group!` で URL → コントローラー（`routes::action` が `AppState` を渡す） |
| `backend/src/app/http/kernel.rs` | `app/Http/Kernel.php` | `HttpKernel`: hyper の受付ループ・グローバルミドルウェア・ディスパッチ（HEAD・405 + Allow・404 / SPA フォールバック） |
| `backend/src/app/http/controllers/` | `app/Http/Controllers` | `index` / `store` / `show` / `destroy` などのアクション関数（`async fn(AppState, ferro::Request) -> ApiResult<HttpResponse>`） |
| `backend/src/app/http/requests/` | `app/Http/Requests` | FormRequest（1 ルート = 1 型。`validated::<T>(&mut req)` で取り出す。検証ルールは `rules.rs`） |
| `backend/src/app/http/resources/` | `app/Http/Resources` | JsonResource（`Serialize` 構造体で応答の形を固定） |
| `backend/src/app/http/middleware/` | `app/Http/Middleware` | ferro の `Middleware`（レート制限・Cache-Control・セキュリティヘッダ・JSON ボディ検査・SPA 配信）と `Auth::from_request` |
| `backend/src/app/policies/` | `app/Policies` | 認可（`CommunityPolicy::authorize_manage`） |
| `backend/src/app/exceptions/` | `app/Exceptions` | `ApiError` とドメイン / ユースケースのエラー → HTTP の変換 |
| `backend/src/app/providers/` | `app/Providers` | サービスコンテナ `AppState`（ポートにアダプタを結び付ける唯一の場所） |
| `backend/src/application/{auth,community,event}/` | Actions | 1 ユースケース = 1 構造体 + `execute`（調整のみ） |
| `backend/src/domain/{account,community,event,shared}/` | Domain | エンティティ・値オブジェクト・ドメインエラー・ドメインイベント・リポジトリ trait（ferro / sqlx に依存しない） |
| `backend/src/infrastructure/` | — | `database`（接続・マイグレーション）/ `persistence`（sqlx のリポジトリ）/ `security`（`JwtGuard`・`BcryptHasher`） |
| `backend/src/support/` | `Illuminate\Support` | 日時の ISO 8601 変換など |
| `backend/database/migrations/` | `database/migrations` | `sqlx::migrate!` で埋め込み、起動時に未適用分を適用 |
| `backend/tests/feature/` | `tests/Feature` | HTTP テスト（1 バイナリ。`*_test.rs` を観点ごとに分ける） |
| `backend/tests/unit/` | `tests/Unit` | ドメイン・Action（インメモリの偽リポジトリ）・FormRequest・設定のテスト |
| `backend/tests/support/` | `Tests\TestCase` | `TestCase`（`get_json` / `post_json` / `acting_as`）・`TestResponse`（`assert_*`）・ファクトリ |

### Frontend

Leptos 0.8 (CSR) + Trunk + Tailwind CSS — WebAssembly SPA

- `frontend/src/pages/` — ページ（一覧・詳細・作成・イベント作成・ログイン/登録）
- `frontend/src/components/` — 共有 UI (Button, Input, Card, ErrorAlert, Layout, バッジ)
- `frontend/src/auth.rs` — 認証コンテキスト（`provide_auth`）
- `frontend/src/api.rs` / `token.rs` / `types.rs` — API クライアント・トークン保存・DTO
- `frontend/src/utils.rs` — 純粋関数（ラベル変換・絞り込み）。ネイティブでテストできる

### E2E

Rust 製のブラウザ E2E（`meetup-e2e`。chromiumoxide で Chrome DevTools Protocol を直接操作）。auth / community / member / event のユーザーフローを検証する。詳細は `e2e/CLAUDE.md`。

- テストごとに backend を同一プロセスで起動する（インメモリ SQLite・空きポート・`target/e2e-dist` のビルド済み SPA を同一オリジンで配信）。`d dev` や他の worktree とポートを共有しない
- `e2e/src/page.rs` が Playwright 風の自動待機付き Locator（`get_by_role` / `get_by_label` / `get_by_text`）を提供する
- テストは `#[ignore]` 付きで、`cargo test --workspace` では実行されない（`d e2e` で実行）

## Core Patterns

- **Result<T, E>** — ドメインのメソッドと Action の戻り値。`panic` / `unwrap` で失敗を表現しない
- **Discriminated Union Errors** — 集約の不変条件違反はドメインのエラー（`MembershipError` / `EventScheduleError`）、ユースケースの失敗は Action ごとのエラー enum（`JoinCommunityError::AlreadyMember` など）。`app/exceptions/handler.rs` の `impl From<XxxError> for ApiError` で HTTP にマップする
- **リポジトリはポート** — `domain/*/repository.rs` の trait（`fn ... -> impl Future + Send`）を `infrastructure/persistence` が sqlx で実装する。失敗は `RepositoryError`（`UniqueViolation` / `Unavailable`）に変換し、sqlx の型をドメインに漏らさない
- **newtype ID と列挙型** — `AccountId` / `CommunityId` / `MemberId` / `EventId`（`entity_id!`）と `CommunityVisibility` / `MemberRole` など（`string_enum!`）。文字列リテラルを直書きしない
- **FormRequest → Auth → Policy → Action → Resource** — controller の処理順。controller の先頭で `validated(&mut req).await?` を呼び、検証（400）が認証（401）より先に走る。`Auth::from_request` は拒否せず、`auth.authenticated()?` で 401 を返す
- **EventDispatcher** — In-memory `EventDispatcher<E>`（`dispatch` / `listen`）for cross-context side effects
- **Action は orchestration only** — `Utc::now()` と ID 生成は controller から受け取る

## Coding Conventions

@docs/conventions/coding.md

## Testing

@docs/conventions/testing.md

## Quality Gates

**AI が実装完了前に必ず実行すること: `d review`** — `cargo fmt --check` / `clippy -D warnings`（native + wasm32）/ `cargo test --workspace`。

- **git pre-commit（lefthook）**: コミット時に cargo fmt / clippy / test が自動実行される（`lefthook.yml`）。`d install` が `lefthook install` で有効化する（worktree ごとに必要）
- **GitHub Actions CI**: push(main) / PR で `quality` ジョブ、PR のときのみ `e2e` ジョブ。`--no-verify` でローカルゲートを迂回しても CI が最後の砦になる → [CI・品質ゲート](docs/wiki/infra/ci-quality-gates.md)
- **AI ハーネス hook（1 本 / `.claude/hooks/` / Claude Code 専用）**: secret-leak-detector（Bash 出力監視）。lint / 型チェック / テストは lefthook と CI が担い、hook は**そこで代替できない AI 固有のリスクだけ**を見る。npm 撤去に伴い dep-install-guard（`npm install` ガード）と prettier-format（e2e の TS 整形）は役目を終えて削除した（→ [decision-log](docs/decision-logs/arch-20261127-e2e-in-rust.md)）。発火タイミングの一覧は [AI hooks](docs/wiki/infra/ai-hooks.md)

品質ゲート本体は `lefthook.yml` の git pre-commit と CI で AI 非依存に管理する（AI hook が無効でもゲートは効く）。かつて Copilot CLI との併用対応（`.github/hooks/hooks.json`）と、lefthook / CI と重複する hook 2 本を持っていたが、Claude Code 専用に一本化して撤去した（→ [decision-log](docs/decision-logs/arch-20260915-claude-code-only-harness.md)）。

## Security

- 認証: controller で `Auth::from_request(&state, &req)`（`app/http/middleware/authenticate.rs`）を作り、認証必須なら `auth.authenticated()?`（401）、任意なら `auth.id()` を使い分ける。トークンの発行・検証は `infrastructure/security/jwt.rs` の `JwtGuard`。JWT は HS256・24 時間有効。`JWT_SECRET` が未設定または 32 バイト未満なら起動しない（既定値へのフォールバック禁止。compose も既定値を持たず `.env` 必須）
- 入力検証: 全 API エンドポイントを FormRequest（`app/http/requests/`。ルールは `rules.rs`）で検証する
- 認可: メンバー管理・イベント作成は `app/policies/community_policy.rs` を通す（ACTIVE な OWNER / ADMIN のみ。存在有無も漏らさず 403）
- SQL は sqlx の **バインドパラメータのみ**（文字列連結禁止。SQL インジェクション防止）
- エラーレスポンスにスタックトレースや DB エラー詳細を含めない（`Internal` は 500 + 固定文言。ログには種別のみ）
- 機密ファイル（.env, credentials, *.pem, *.key）を読み書きしない
  - 防御は 2 層: ①**実シークレットを作業ツリーに置かない**（`.env` は `.gitignore` 済み、共有するのは `.env.example` のみ）②`secret-leak-detector.sh` による Bash 出力の出口検査
  - `settings.json` の deny リスト（読み取りコマンドの列挙）は `node -e` 等で容易に回避でき、上記 2 層に対する実効的な上積みが無い一方で保守コストが高かったため撤去した（→ [decision-log](docs/decision-logs/arch-20260915-claude-code-only-harness.md)）

## Gotchas

- フロントエンドのビルドには `trunk` と `wasm32-unknown-unknown` ターゲットが必要（Docker イメージには導入済み）
- `trunk serve` は `/auth` `/communities` `/health` を backend (3000) へプロキシする（`frontend/Trunk.toml`）。本番は `FRONTEND_DIST=frontend/dist` を指定した backend が API と SPA を同一ポートで配信する（`Accept: text/html` のページ遷移は API と同じパスでも index.html を返す）
- DB スキーマは `backend/database/migrations/*.sql`（sqlx のマイグレーション。ビルド時に埋め込み、起動時に未適用分だけを適用する）。スキーマを変えるときは**既存ファイルを編集せず新しいファイルを足す**（適用済みファイルのチェックサムが変わると起動に失敗する）
- コミュニティ一覧は未ログイン時 PUBLIC のみ返す（旧 TS 実装は repository が visibility 条件を無視しており非公開も返していた。Rust 版で意図どおりに修正）
- ferro-rs は `=0.3.10` に固定している（pre-1.0 でマイナー版ごとに破壊的変更がある）。`default-features = false` で使い、ferro の `Server` / `TestClient` は使わない（405・413・415・HEAD・接続元 IP・停止シグナルでの新規受付の停止・slowloris 対策（ヘッダ 10 秒 / リクエスト 30 秒 / 接続の寿命 60 秒 / 同時 1024 接続 / 429 で切断）を `HttpKernel` が担う。処理中の接続の完了は待たない）。ボディ付きリクエストは `Content-Length` 必須（chunked は 411）。ボディの長さは hyper が解析した値（`BodyLength`）で判定する
- インメモリ SQLite は接続ごとに別 DB になるため、`:memory:` では接続プールを 1 本に固定している
- `trunk` / `cargo` の初回ビルドは数分かかる
- E2E のブラウザは自動検出（Docker は Debian の `chromium`、CI はランナーの Google Chrome）。`CHROME=<実行ファイル>` で差し替えられる。SPA は `d e2e` が毎回 `target/e2e-dist` にビルドし直す（`d dev` の `frontend/dist` とは別）

## Context Management

- タスク間で `/clear` を実行し、コンテキストをリセットする
- 調査はサブエージェントに委譲し、メインコンテキストを保護する。調査は `docs/wiki/index.md` を起点にし、発見が再利用価値を持つ場合は `/wiki ingest` で Wiki に還元する
- コンパクション時は変更ファイル一覧とテストコマンドを保持する
