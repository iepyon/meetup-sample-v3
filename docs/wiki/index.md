# Wiki Index

最終更新: 2026-12-03 (ecbfc0a + backend を axum から ferro-rs 0.3.10 へ移行した未コミット作業ツリー)

運用ルールは [SCHEMA.md](SCHEMA.md)、操作は `/wiki` スキル（compile / ingest / query / lint / sync）。

## Contexts

- [auth (backend)](contexts/backend-auth.md) — アカウント登録・ログイン・JWT 発行と現在アカウント取得（Action は RegisterAccount / AttemptLogin / GetAccount）
- [community (backend)](contexts/backend-community.md) — コミュニティ作成・閲覧とメンバーシップ管理（参加・脱退・承認・拒否）。Action 構造体 + CommunityPolicy、メンバー一覧は Read モデル
- [event (backend)](contexts/backend-event.md) — コミュニティ配下のイベント作成（DRAFT）とイベント一覧。Action は CreateEvent / ListEvents
- [shared（共有カーネルと横断基盤）](contexts/backend-shared.md) — domain/shared の共有カーネル（ID・列挙マクロ・Page・RepositoryError・EventDispatcher）と、bootstrap / config / app/http の横断基盤（HttpKernel・ferro の Middleware・例外ハンドラ・OpenAPI）
- [infrastructure (backend)](contexts/backend-infrastructure.md) — ポートのアダプタ（database = 接続と sqlx::migrate! / persistence = Sqlite*Repository / security = JwtGuard・BcryptHasher）とテストの構成（feature / unit / support。TestCase は空きポートで HttpKernel を起動）
- [auth (frontend)](contexts/frontend-auth.md) — ログイン・登録画面と認証状態管理（Auth コンテキスト / token / api クライアント）
- [community (frontend)](contexts/frontend-community.md) — コミュニティ・イベント・メンバーの一覧/詳細/作成画面と共有 UI・ルート・proxy

## Domain

bounded context 別サブフォルダで整理（横断ページは domain/ 直下）。

### auth

- [Account 集約](domain/auth/account.md) — 認証の主体となるアカウント。メールは値オブジェクト Email（小文字化）で、登録時に重複を禁止

### community

- [Community 集約](domain/community/community.md) — コミュニティ本体。作成時にオーナーメンバーを同時生成、カテゴリと公開設定を持つ
- [CommunityMember 集約](domain/community/community-member.md) — コミュニティへの所属。role（OWNER/ADMIN/MEMBER）と status（PENDING/ACTIVE）を持ち、承認・拒否・脱退の不変条件は MembershipError で表す
- [メンバーシップのロールと権限](domain/community/membership-rules.md) — 誰が何をできるか — OWNER/ADMIN/MEMBER の権限と PUBLIC/PRIVATE の違い（認可は CommunityPolicy、可視性は Community::is_visible_to）

### event

- [Event 集約](domain/event/event.md) — コミュニティ配下のイベント。Event::schedule で必ず DRAFT 生成、日程の不変条件は EventScheduleError
- [イベントのライフサイクル](domain/event/event-lifecycle.md) — EventStatus の現状 — 遷移関数は未実装、DRAFT のみ生成される。公開/終了/中止の遷移条件は設計のみ

### participation（設計のみ・未実装）

- [Participation 集約](domain/participation/participation.md) — 参加申込の状態（申込/待ち/確定/キャンセル）。満席時のキャンセル待ちを担う CORE
- [キャンセル待ちと自動繰り上げ](domain/participation/waitlist-promotion.md) — キャンセル時の先頭自動繰り上げ。発火条件（previousStatus）と暴発ガード

### checkin（設計のみ・未実装）

- [CheckIn 集約](domain/checkin/checkin.md) — 当日来場の記録。承認済みのみ・1 参加 1 回

### notification（設計のみ・未実装）

- [Notification 集約](domain/notification/notification.md) — 通知レコードと 6 種の宛先ルール。編集通知は意図的に無し（D5）

### 横断

- [ドメインイベント一覧](domain/domain-events.md) — 実装済み 7 イベント（発行元 Action。dispatch のみ・リスナーゼロ）と、設計のみの参加/通知イベント・ポリシー連鎖
- [ユビキタス言語（用語集）](domain/glossary.md) — ドメイン用語の日本語⇔コード上の英語名の対応表

## Patterns

- [Laravel 風構成 + DDD の層](patterns/laravel-style-layout.md) — ferro-rs 上の Laravel 風ディレクトリと DDD の 4 層の対応、自前の HttpKernel、1 リクエストの流れ、新しいエンドポイントの追加手順
- [リポジトリはポート](patterns/repository-port.md) — domain の repository trait（impl Future + Send）を infrastructure/persistence の Sqlite*Repository が実装し、失敗を RepositoryError に変換する
- [Result<T, E>](patterns/result-type.md) — 例外を投げず成功/失敗を型で表現する。std の Result + ドメインエラー / Action ごとのエラー enum
- [Branded Types（newtype ID）](patterns/branded-types.md) — 旧 TS 実装の型安全な ID に相当する newtype ID（AccountId / CommunityId / MemberId / EventId）を entity_id! マクロで定義し、取り違えをコンパイル時に防ぐ
- [Discriminated Union Errors](patterns/discriminated-union-errors.md) — 集約の不変条件はドメインエラー（MembershipError / EventScheduleError）、ユースケースの失敗は Action ごとの enum で表し、app/exceptions/handler.rs の From<…> for ApiError で HTTP に変換する
- [Schema-derived Types（列挙型の単一定義）](patterns/schema-derived-types.md) — 列挙値は string_enum! マクロの 1 箇所の定義から型・文字列定数・parse を導出する
- [FormRequest 検証と手書き OpenAPI](patterns/openapi-driven-validation.md) — app/http/requests の FormRequest（1 ルート = 1 型。ルールは rules.rs、違反は 400 VALIDATION_ERROR）と app/http/openapi.rs の手書き OpenAPI JSON
- [Event Bus（EventDispatcher）](patterns/event-bus.md) — コンテキスト間連携をドメインイベントで疎結合化する EventDispatcher<E>（dispatch / listen）。現状は dispatch のみでリスナーゼロ
- [Readonly Interface（不変の集約と &self の遷移メソッド）](patterns/readonly-interface.md) — 集約を &mut self で書き換えず、ファクトリ（関連関数）と &self の遷移メソッドが新しい値を返す形で不変的に扱う

## Infra

- [Docker 開発環境](infra/docker-dev.md) — 単一常駐コンテナに exec する docker-dev.sh の仕組み（cargo / trunk / E2E 用 chromium）と WITH_CLAUDE
- [worktree 運用](infra/worktree.md) — worktree ごとに独立 Compose プロジェクト・独立ポートで main と同時起動する仕組み
- [CI・品質ゲート](infra/ci-quality-gates.md) — 3 層の品質ゲート（lefthook pre-commit / GitHub Actions / d review の中身）。cargo fmt / clippy / test が中核
- [AI hooks](infra/ai-hooks.md) — Claude Code 用 hook は secret-leak-detector の 1 本のみ。発火タイミングと、lefthook / CI との役割分担
