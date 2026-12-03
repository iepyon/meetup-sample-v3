# Coding Conventions

## ファイル・命名

- ファイル名は `snake_case.rs`。backend は Laravel の構成 + DDD の層に置く（一覧は AGENTS.md の Architecture）:
  - HTTP: `app/http/controllers/<resource>_controller.rs`・`app/http/requests/<context>.rs`（`XxxRequest`）・`app/http/resources/<model>_resource.rs`（`XxxResource`）・`app/http/middleware/<動詞句>.rs`・`app/policies/<model>_policy.rs`
  - ユースケース: `application/<context>/<動詞_目的語>.rs`（1 ファイル 1 Action。例: `join_community.rs` の `JoinCommunity` / `JoinCommunityCommand` / `JoinCommunityError`）
  - ドメイン: `domain/<context>/{model.rs, errors.rs, events.rs, repository.rs}`（集約が複数あれば `member.rs` のように分ける。`<context>/<context>.rs` は clippy の `module_inception` になるため避ける）
  - アダプタ: `infrastructure/persistence/<model>_repository.rs`（`SqliteXxxRepository`）
- 依存の向き: `app` → `application` → `domain` ← `infrastructure`。`domain` は ferro / sqlx / serde に依存しない。`application` は ferro / sqlx に依存しない
- controller のアクション名は Laravel のリソースコントローラーに合わせる: `index` / `store` / `show` / `destroy`（それ以外は `approve` のような動詞）
- 関数は最大 50 行、ファイルは最大 400 行（ハード上限 800 行）
- `unwrap()` / `expect()` / `panic!` は本番コードで使わない（テストと起動時の fail-fast を除く）。`unsafe` は原則禁止
- `cargo fmt --all` と `cargo clippy --workspace --all-targets -- -D warnings` を常に通す（frontend は `--target wasm32-unknown-unknown` でも）

## ドメインロジック

- ファクトリ（`Community::create` / `Event::schedule`）と遷移メソッド（`member.approve()` など）は集約の型に置き、不変条件違反は `Result<T, ドメインエラー>` で返す
- **Action は orchestration only** — `application/` の Action はリポジトリの呼び出し・ドメインへの委譲・イベント発行だけを行う。依存はフィールド（ジェネリクスで受けるポート）に持ち、`execute` を 1 つだけ公開する
- Action 内で禁止: `Utc::now()`、ID の直接生成（controller から受け取る）、集約の部分更新
- ID は `entity_id!` の newtype（`CommunityId` など）、列挙値は `string_enum!` の列挙型（`CommunityVisibility` など）を使い、文字列リテラルを直書きしない
- リポジトリ trait のメソッドは `fn ... -> impl Future<Output = Result<_, RepositoryError>> + Send`（実装側は `async fn` でよい）。`async fn` を trait に直接書くと Send 境界が付かず ferro のハンドラ（`Send` な Future が必要）で使えない
- 入力制約は FormRequest（`app/http/requests/`。ルールは `rules.rs`）とドメインに集約し、`app/http/openapi.rs` と食い違わせない

## HTTP / エラー

- controller は FormRequest で検証（400）→ `Auth` で認証（401）→ Policy で認可（403）→ Action → Resource の順で処理する。アクションは `pub async fn x(state: AppState, mut req: Request) -> ApiResult<HttpResponse>` とし、**最初に** `let request: XxxRequest = validated(&mut req).await?;`、次に `Auth::from_request(&state, &req)` を呼ぶ。応答は `respond(StatusCode::OK, resource)`
- ルートは `routes/{api,web}.rs` で ferro の `get!` / `post!` / `group!` と `routes::action(&state, controller::x)` で登録する。ferro の `Server`・`Cache`・`Throttle`・セッション認証・ORM・ルート単位ミドルウェアは使わない（理由は `docs/decision-logs/arch-20261203-adopt-ferro-rs.md`）
- 応答 JSON は Resource（`Serialize` 構造体、`#[serde(rename_all = "camelCase")]`）で作り、ドメインモデルを直接シリアライズしない
- エラーは `app/exceptions/handler.rs` の `impl From<XxxError> for ApiError` で HTTP にマップする。`Internal` は詳細を返さず 500（sqlx のエラーメッセージはクエリ引数を含み得るため、`persistence::db_error` がログに操作名と種別だけを出す）
- エラー本文は `{ "code": "...", "message": "..." }` 形式

## SQL

- sqlx は **バインドパラメータのみ**使う（`.bind()` / `QueryBuilder::push_bind`）。値を SQL 文字列へ連結しない
- 日時は `support/time.rs` の ISO 8601 文字列（ミリ秒・Z）で保存・出力する
- スキーマは `backend/database/migrations/<YYYYMMDDHHMMSS>_<内容>.sql`（`sqlx::migrate!` で埋め込み、起動時に未適用分を適用）。適用済みのファイルは編集せず、変更は新しいファイルで足す
