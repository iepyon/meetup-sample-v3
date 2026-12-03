---
type: pattern
title: Readonly Interface（不変の集約と &self の遷移メソッド）
description: 集約を &mut self で書き換えず、ファクトリ（関連関数）と &self の遷移メソッドが新しい値を返す形で不変的に扱う
tags: [immutability, core-pattern]
sources:
  - backend/src/domain/community/model.rs
  - backend/src/domain/community/member.rs
  - backend/src/domain/event/model.rs
  - backend/src/domain/account/model.rs
  - frontend/src/types.rs
  - docs/decision-logs/arch-20261203-laravel-style-ddd-layout.md
verified: 275bb32
---

# Readonly Interface（不変の集約と &self の遷移メソッド）

TypeScript の `readonly` interface に相当する意図を、Rust では「集約を `&mut self` で書き換えない」規約で実現する。Rust 移行直後はエンティティを振る舞いのないデータ struct とし、遷移を free function（`approve_member(member)` など）にしていたが、Laravel 風構成への組み替えで**ファクトリと遷移を集約のメソッドに移した**（[laravel-style-ddd-layout](../../decision-logs/arch-20261203-laravel-style-ddd-layout.md)）。不変に扱う点は変わらない。

## お手本

- **ファクトリ（関連関数）**: `Community::create(NewCommunity) -> (Community, CommunityMember)`（`domain/community/model.rs`）、`Event::schedule(NewEvent) -> Result<Event, EventScheduleError>`（`domain/event/model.rs`）、`Account::register(NewAccount) -> Account`（`domain/account/model.rs`）。入力は `NewXxx` 構造体で、ID と時刻は呼び出し側（controller）が詰める
- **新しい値を返す遷移**: `CommunityMember::approve(&self) -> Result<Self, MembershipError>`（`domain/community/member.rs`。`Self { status: MemberStatus::Active, ..self.clone() }`）
- **別エンティティを生む操作**: `Community::admit(&self, account_id, member_id, now) -> CommunityMember`（PUBLIC は ACTIVE、PRIVATE は PENDING）
- **検査だけの操作**（削除の前提条件）: `ensure_can_leave(&self) -> Result<(), MembershipError>` / `ensure_rejectable(&self)`
- **問い合わせ**: `Community::is_public` / `is_visible_to(Option<&CommunityMember>)`、`CommunityMember::is_active` / `has_active_role(&[MemberRole])` / `can_review_applications`
- frontend も同様: `frontend/src/types.rs` の `Community` / `CommunityMember` は DTO の struct

## ルール

- 集約に `&mut self` で状態を変えるメソッドを生やさない。遷移は `&self` を受けて新しい値（または `Result`）を返す
- 集約の部分更新（struct update 構文 `..x.clone()` での組み立て）を Action 内で行うのは禁止 — 遷移はドメインのメソッドに置く（[UseCase orchestration only](../../decision-logs/arch-20260419-usecase-orchestration-only.md)）
- 応答への変換は集約に持たせない（Resource の責務。旧 `to_response()` は廃止）
- 注意: フィールドは `pub` で、TS の `readonly` のような型レベルの不変保証はコンパイラが強制しない（`let mut` で書き換えない規約で守る）

## 関連

- 各集約の実際のメソッド一覧は [domain/](../domain/) の集約ページ参照
- [Result 型](result-type.md) / [Schema-derived types](schema-derived-types.md)
