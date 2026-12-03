---
type: domain
title: Event 集約
description: コミュニティ配下のイベント。Event::schedule で必ず DRAFT 生成、日程の不変条件は EventScheduleError
tags: [aggregate, event]
sources:
  - backend/src/domain/event/model.rs
  - backend/src/domain/event/errors.rs
  - backend/src/application/event/create_event.rs
  - backend/src/application/event/list_events.rs
  - backend/src/app/http/controllers/community_event_controller.rs
  - backend/src/app/http/requests/event.rs
  - backend/src/infrastructure/persistence/event_repository.rs
  - backend/database/migrations/20261203000000_create_initial_tables.sql
  - docs/eventstorming/eventstorming-20260712-1141.dml.yaml
  - docs/issues-20260712.md
verified: 275bb32
---

# Event 集約

コミュニティ配下で開催されるイベント。コードは `domain/event/`。

## フィールド（domain/event/model.rs の `Event`）

| フィールド | 型 | 制約 |
|---|---|---|
| id | `EventId` | UUID |
| community_id | `CommunityId` | `communities.id` への外部キー |
| created_by | `AccountId` | 作成者（`accounts.id` への外部キー。API レスポンスの `EventResource` には含めない） |
| title | `String` | 1〜100 文字（`StoreEventRequest` の `required_string`） |
| description | `Option<String>` | 最大 1000 文字・nullable |
| starts_at / ends_at | `DateTime<Utc>` | RFC 3339 の date-time（`required_datetime`） |
| format | `EventFormat` | `ONLINE` \| `OFFLINE` \| `HYBRID` |
| capacity | `i64` | 整数 1〜1000（`required_int`） |
| status | `EventStatus` | `DRAFT` \| `PUBLISHED` \| `CLOSED` \| `CANCELLED` |
| created_at / updated_at | `DateTime<Utc>` | — |

## factory・遷移

- `Event::schedule(NewEvent) -> Result<Event, EventScheduleError>` — 生成時は必ず `status=DRAFT`。`NewEvent.now`（controller が渡す現在時刻）と比較する
- 状態遷移メソッドは未実装（[イベントのライフサイクル](event-lifecycle.md)）

## 不変条件・業務ルール

- **日程ルール**: `starts_at <= now` → `EventScheduleError::StartsInPast`（422 `EVENT_DATE_IN_PAST`）、`ends_at <= starts_at` → `EndsBeforeStart`（422 `EVENT_END_BEFORE_START`）— 強制ポイント: `Event::schedule`（DB 制約なし）。Action `CreateEvent` は `CreateEventError::Schedule(..)` として包む
- **入力の値域**（title・description の長さ、capacity 1〜1000、format）— 強制ポイント: FormRequest `StoreEventRequest`。format / status は DB CHECK 制約もあるが、長さ・capacity は DB 制約なし
- **作成できるのは ACTIVE な OWNER / ADMIN のみ** — 強制ポイント: `community_event_controller::store` が呼ぶ `CommunityPolicy::authorize_manage`（非 OWNER/ADMIN は 403。[メンバーシップのルール](../community/membership-rules.md)）
- **一覧はコミュニティの可視性に従う** — PRIVATE で ACTIVE メンバーでなければ 404 `COMMUNITY_NOT_FOUND`。強制ポイント: Action `ListEvents` が先に `GetCommunity` を実行
- **DRAFT は作成者本人のみ閲覧可** — 強制ポイント: `SqliteEventRepository::paginate_for_community` の SQL 条件 `(status != 'DRAFT' OR created_by = ?)`（[イベントのライフサイクル](event-lifecycle.md)）
- 作成成功で `EventCreated` を dispatch（Action `CreateEvent`。[ドメインイベント](../domain-events.md)）
- **【設計のみ・D3】定員は確定者数（APPROVED）を下回る値に減らせない** — 編集（`UpdateEvent`）時に `newCapacity < approvedCount` なら `CapacityBelowApprovedCountError`。超過状態は満席判定（`GetRemainingCapacity`）を狂わせ、キャンセル時の自動繰り上げが超過を膨らませるため。強制ポイント: 未実装（設計のみ）。participation BC の確定者数取得に依存する。決定は EventStorming セッション `meetup-20260712` の D3

## 現状の実装

- **実装済み**: DRAFT でのイベント作成・一覧・可視性ルール
- **先行定義**: `EventStatus` の `PUBLISHED` / `CLOSED` / `CANCELLED` は enum 値のみで、**遷移させるメソッドは未実装**（[イベントのライフサイクル](event-lifecycle.md)）
- **未実装（設計のみ）**: 上記 D3 の定員減員ガード（`CapacityBelowApprovedCountError`）。DML / issue にのみ存在する新ルール

## 関連

- [event (backend)](../../contexts/backend-event.md) / [用語集](../glossary.md) / [イベントのライフサイクル](event-lifecycle.md)
