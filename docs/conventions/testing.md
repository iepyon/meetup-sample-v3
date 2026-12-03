# Testing Conventions

## Backend

Laravel の `tests/Feature` / `tests/Unit` に合わせ、テストのバイナリを 2 つに分ける（リンクはそれぞれ 1 回）。共通の基盤は `backend/tests/support/`（両バイナリが `#[path = "../support/mod.rs"] mod support;` で読む）。

- **Feature テスト**（`backend/tests/feature/`）: HTTP リクエストを送り、応答と副作用を検証する。観点ごとに `<観点>_test.rs`: `auth_test`（認証）/ `community_test`（コミュニティ）/ `member_test`（参加・脱退・ロール）/ `member_review_test`（参加申請の審査）/ `member_list_test`（メンバー一覧）/ `event_test`（イベント）/ `http_test`（404・405（OPTIONS 含む）・HEAD・411・413・415・ヘッダの重複によるすり抜け・セキュリティヘッダ・`/_ferro/*` 非公開・OpenAPI）/ `rate_limit_test`（レート制限・Cache-Control）/ `spa_test`（本番構成の SPA 配信）。新しい観点は `main.rs` に `mod` を足す。絞り込みは `cargo test -p meetup-backend --test feature member_test::`
  - `let case = TestCase::new().await;` がテストごとにインメモリ SQLite のアプリを作る（Laravel の `RefreshDatabase`。本番と同じ `HttpKernel` を `127.0.0.1:0` で起動し、hyper のクライアントで実際の HTTP を送る。`TestCase` の破棄で停止）。レート制限や SPA 配信を変えるときは `TestCase::build(|app| app.with_frontend(..)).await`
  - リクエスト: `case.get_json(uri)` / `post_json(uri, body)` / `post` / `patch` / `delete`、認証付きは `case.acting_as(&user).post_json(..)`、任意のトークン・ヘッダは `case.request().with_token(..)` / `.with_header(..)`
  - アサーションは `TestResponse` を連ねる: `assert_ok()` / `assert_created()` / `assert_error(StatusCode::CONFLICT, "ALREADY_MEMBER")` / `assert_validation_error()` / `assert_json_path("members.0.status", "PENDING")` / `assert_json_missing("account.passwordHash")` / `assert_json_count(..)` / `assert_header(..)`
  - データはファクトリで作る: `case.create_user("name")`・`case.community("name").private().create(&owner)`・`case.join(&user, &id)`・`event_payload(開始, 終了)`。API で作れない状態だけ `case.promote_to_admin(&member_id)` / `case.update_member(..)` で DB を直接変える
- **Unit テスト**（`backend/tests/unit/`）: 公開 API を HTTP なしで検証する
  - `domain/` — 集約のファクトリ・遷移・値オブジェクト
  - `application/` — Action を `fakes.rs` のインメモリ実装（`InMemoryDatabase` が全リポジトリ trait を実装し、一意制約も再現する。`FakeHasher`）で検証する
  - `http/` — 検証ルール（`rules`）と FormRequest（`RequestInput::new(params, query, body)` で入力を組み立てる）
  - `config_test` — `Config::from_lookup` に表を渡して環境変数の読み取りを検証する
- **モジュール内テスト**（`#[cfg(test)] mod tests`）: 非公開の関数だけ（ミドルウェアの IP 判定、JWT の内部、URL 正規化など）。60 行を超えたら `<モジュール>/tests.rs` に出す（例: `app/http/middleware/throttle_requests/tests.rs`）
- エンドポイントごとに正常系・異常系（400/401/403/404/409/422）と可視性（PRIVATE の 404、DRAFT は作成者のみ等）を Feature テストで検証する。ドメインの分岐は Unit テストで網羅する
- カバレッジ目標: 80% 以上（`cargo llvm-cov` を導入している場合）

## Frontend
- 純粋関数（`frontend/src/utils.rs`）と DTO（`types.rs`）は単体テスト（`utils/tests.rs` / `types/tests.rs`。ネイティブで `cargo test -p meetup-frontend`）
- ページ・コンポーネントの単体テストは書かない — 純粋関数テスト + E2E でカバーする

## E2E
- Rust（chromiumoxide）: `e2e/tests/*.rs`。全テストの `test!` に `#[tokio::test(flavor = "multi_thread")]` と `#[ignore = "E2E: ..."]` を付け、`d e2e` で実行する
- `E2e::start()` がテストごとに backend を同一プロセスで起動し（インメモリ SQLite・空きポート・ビルド済み SPA）、専用プロファイルの Chromium を開く。テスト間でデータもブラウザ状態も共有しない
- ロケーターは `get_by_role` / `get_by_label` / `get_by_text` を優先する。否定のアサーション（`expect_hidden` など）の前に、肯定の状態を待つ

## Test naming
- テストは `meetup-test-macros` の `describe!` / `test!` で書き、テスト名を**日本語の文字列**で付ける（Jest / Playwright の describe / test 相当。単体・統合・E2E のすべてで使う）

  ```rust
  use meetup_test_macros::describe;

  describe!("認証", {
      describe!("新規登録", {
          test!("同じメールアドレスの登録は 409 になる", async {
              // ...
          });
      });
  });
  ```

- `describe!` は `mod` に、`test!` はテスト関数に展開される。名前の文字列は識別子に変換される（空白・記号の並びは `_` 1 つにし、先頭・末尾のものは削る。数字始まりは `_` を前置）。`cargo test` の表示は `認証::新規登録::同じメールアドレスの登録は_409_になる` で、絞り込みもこの形で書く（例: `cargo test 公開_GET_パス`）
- 同じ `describe!` の中で変換後の名前が重なるとコンパイルエラーになる。また生成された `mod` / `fn` は兄弟の名前を覆い隠すので、ヘルパーやクレートと同じ名前（`app` など）は付けない
- 本体が `async { … }` なら `#[tokio::test]`、`{ … }` なら `#[test]` が付く。`#[tokio::test(flavor = "multi_thread")]` などのテスト属性や `#[ignore = "…"]` は `test!` の直前に書く（テスト属性を書けば既定の属性は付かない）
- マクロ自身のテストも `test-macros/tests/naming.rs` で `describe!` / `test!` を使う（変換結果は生成された `mod` を名前で呼べるかで確かめる）
- ヘルパー関数は `describe!` の外（または中）に普通に書ける。`describe!` は `use super::*;` を持つ
- 英字の略語・HTTP ステータス・識別子は原文どおりに書く（`409`、`X-Forwarded-For`、`PENDING` など）。名前が長いと rustfmt が `test!(` を縦に展開するが、それが rustfmt の正しい整形
- **Acceptance criteria mapping**: Each issue acceptance criterion maps 1:1 to a test name
