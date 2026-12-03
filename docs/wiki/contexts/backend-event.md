---
type: context
title: event (backend)
description: コミュニティ配下のイベント作成（DRAFT）とイベント一覧。Action は CreateEvent / ListEvents
tags: [backend, event]
sources:
  - backend/src/routes/api.rs
  - backend/src/app/http/controllers/community_event_controller.rs
  - backend/src/app/http/requests/event.rs
  - backend/src/app/http/resources/event_resource.rs
  - backend/src/application/event
  - backend/src/domain/event
  - backend/src/infrastructure/persistence/event_repository.rs
  - docs/decision-logs/arch-20261203-laravel-style-ddd-layout.md
verified: 275bb32
---

# event (backend)

コミュニティ配下のイベント作成とライフサイクルを担う bounded context。層の構成は [Laravel 風構成](../patterns/laravel-style-layout.md)。

## エンドポイント（`app/http/controllers/community_event_controller.rs`、ルートは `routes/api.rs`）

| メソッド | パス | 関数 | FormRequest | 認証 / 認可 | 内容 |
|---|---|---|---|---|---|
| GET | /communities/{id}/events | `index` | `IndexEventRequest` | 任意（`auth.id()`） | 一覧（`limit` / `offset`）。コミュニティ詳細と同じ可視性規則、DRAFT は作成者本人のみ。開始日時の昇順。要素は `EventSummaryResource`（説明・作成日時を含めない） |
| POST | /communities/{id}/events | `store` | `StoreEventRequest` | 必須 + `CommunityPolicy::authorize_manage` | 作成。DRAFT で 201 `{event}`（`EventResource`） |

`StoreEventRequest` の検証: title 1〜100 / description 最大 1000・nullable / `startsAt`・`endsAt` は RFC 3339 / format は `EventFormat::ALL` / capacity 1〜1000。順序は検証 400 → 認証 401 → 認可 403 → Action（404 / 422）。

## 構成

- **Action**（`application/event/`）
  - `CreateEvent { communities, events, dispatcher }.execute(NewEvent)` — コミュニティ存在確認 → `Event::schedule`（日程の不変条件）→ `save` → `EventCreated` を dispatch。作成権限は呼び出し側（Policy）で確認済みの前提
  - `ListEvents { communities, members, events }.execute(&community_id, viewer, page)` — まず `GetCommunity` を実行して可視性を確かめ（PRIVATE の非 ACTIVE メンバーは `CommunityNotFound` = 404）、`EventRepository::paginate_for_community` を呼ぶ
- **ドメイン**（`domain/event/`）: `Event` / `EventId` / `NewEvent` / `EventFormat` / `EventStatus`（`model.rs`）、`EventScheduleError`（`errors.rs`）、`EventCreated`（`events.rs`）、ポート `EventRepository`
- **エラー**: `CreateEventError { CommunityNotFound, Schedule(EventScheduleError), Internal }`、`ListEventsError { CommunityNotFound, Internal }`（`From<GetCommunityError>` あり）。HTTP への変換は `app/exceptions/handler.rs`（`Schedule(e)` は `EventScheduleError` の変換に委譲して 422）

## 特記

- DRAFT の可視性は SQL 条件 `(status != 'DRAFT' OR created_by = ?)`（`SqliteEventRepository::paginate_for_community`。閲覧者なしは空文字を bind し、UUID の `created_by` とは一致しない）
- **community への依存**: `ListEvents` が `application::community::GetCommunity` を、`store` が `CommunityPolicy` を使い、Action は `CommunityRepository` / `CommunityMemberRepository` をジェネリクスで受ける。依存方向は event → community の一方向
- ディスパッチャは `state.event_events()`（`EventDispatcher<EventCreated>`）で community 用とは**別インスタンス**。`EventCreated` を dispatch するがリスナーなし（[Event Bus](../patterns/event-bus.md)）

## 関連

- [Event 集約](../domain/event/event.md) / [イベントのライフサイクル](../domain/event/event-lifecycle.md)
- [community (backend)](backend-community.md)
