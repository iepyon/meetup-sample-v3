---
type: pattern
title: Event Bus（EventDispatcher）
description: コンテキスト間連携をドメインイベントで疎結合化する EventDispatcher<E>（dispatch / listen）。現状は dispatch のみでリスナーゼロ
tags: [domain-events, core-pattern]
sources:
  - backend/src/domain/shared/event_dispatcher.rs
  - backend/src/app/providers/app_service_provider.rs
  - backend/src/domain/community/events.rs
  - backend/src/domain/event/events.rs
  - backend/src/application/community/create_community.rs
  - docs/decision-logs/arch-20260419-in-memory-event-bus.md
  - docs/decision-logs/arch-20261203-laravel-style-ddd-layout.md
verified: ecbfc0a
---

# Event Bus（EventDispatcher）

モジュラーモノリス内のコンテキスト間連携をドメインイベントで疎結合化する。なぜインメモリかは [in-memory-event-bus](../../decision-logs/arch-20260419-in-memory-event-bus.md) 参照。Laravel 風構成への組み替えで `EventBus`（`publish` / `subscribe`）は `EventDispatcher`（`dispatch` / `listen`。Laravel の `Event::dispatch` / `Event::listen` 相当）に改名された（[laravel-style-ddd-layout](../../decision-logs/arch-20261203-laravel-style-ddd-layout.md)）。

## 実装（backend/src/domain/shared/event_dispatcher.rs）

- `EventDispatcher<E>` — `RwLock<Vec<Box<dyn Fn(&E) + Send + Sync>>>` を持つジェネリック struct（`E` に trait 制約なし。`Default` で空のディスパッチャを作る）
  - `listen(listener)` — **イベント種別での絞り込みは無く**、全イベントが全リスナーに渡る。リスナーは同期の `Fn(&E)`
  - `dispatch(&event)` — 登録リスナーを登録順に同期呼び出し
- ドメイン層に置かれ、ferro / sqlx に依存しない

## 使用箇所

- 生成は `app/providers/app_service_provider.rs` の `AppState::new`: `community_events: Arc<EventDispatcher<CommunityDomainEvent>>` と `event_events: Arc<EventDispatcher<EventCreated>>`。controller が `state.community_events()` / `state.event_events()` で取り出し、Action のフィールド（`events` / `dispatcher`）に渡す
- 発行は Action 内で、永続化に成功した後。お手本: `application/community/create_community.rs` の `CreateCommunity::execute`（`save_with_owner` の後に `CommunityDomainEvent::CommunityCreated { … }` を `dispatch`）
- イベント型はコンテキストごとの `events.rs`: `domain/community/events.rs` の enum `CommunityDomainEvent`（メンバーシップ系は共通ペイロード `MembershipChanged { community_id, account_id, member_id, occurred_at }`）、`domain/event/events.rs` の struct `EventCreated`。発火時刻 `occurred_at` は controller が渡した時刻（`EventCreated` は `event.created_at`）
- 一覧と発火条件は [ドメインイベント一覧](../domain/domain-events.md)

## 現状の重要な留意点

**`listen` によるリスナーの登録は現状どこにも無い**（テストを除く）。発行の器だけが用意され、ディスパッチャは 2 つ（community 用・event 用）が別インスタンスで共有もされていない。クロスコンテキストの副作用を追加するときは、リスナーの登録場所（`AppState::new` か、サービスプロバイダ相当の初期化）とディスパッチャの構成から設計が必要。リスナーは同期実行なので、重い処理や async 処理を載せるには設計の見直しが要る。

## ルール

- イベントは enum（または struct）で、コンテキストのドメインイベント型をディスパッチャの型引数にする
- Action は永続化に成功してから `dispatch` する（現状の全 Action がそうなっている）

## 関連

- [Laravel 風構成](laravel-style-layout.md) / [community (backend)](../contexts/backend-community.md)
