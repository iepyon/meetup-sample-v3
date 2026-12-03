---
type: pattern
title: Branded Types（newtype ID）
description: 旧 TS 実装の型安全な ID に相当する newtype ID（AccountId / CommunityId / MemberId / EventId）を entity_id! マクロで定義し、取り違えをコンパイル時に防ぐ
tags: [type-safety, core-pattern, newtype]
sources:
  - backend/src/domain/shared/macros.rs
  - backend/src/domain/account/model.rs
  - backend/src/domain/account/email.rs
  - backend/src/domain/community/model.rs
  - backend/src/domain/community/member.rs
  - backend/src/domain/event/model.rs
  - backend/src/app/http/requests/community.rs
  - backend/src/app/http/controllers/mod.rs
  - docs/decision-logs/arch-20261203-laravel-style-ddd-layout.md
verified: 275bb32
---

# Branded Types（newtype ID）

TypeScript 実装の brand 付き ID（`AccountId` / `CommunityId` …）に相当するものを、Rust の newtype で持つ。Rust 移行直後は ID がすべて `String` で取り違えを型で防げなかったが、Laravel 風構成への組み替えで newtype を導入した（[laravel-style-ddd-layout](../../decision-logs/arch-20261203-laravel-style-ddd-layout.md)）。

## 定義（domain/shared/macros.rs の `entity_id!`）

```
crate::entity_id!(
    /// コミュニティ ID
    CommunityId
);
```

生成されるもの: `pub struct CommunityId(String)`（`Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord`）、`new(impl Into<String>)` / `as_str()` / `into_inner()`、`Display`。中身のフィールドは非公開。

| 型 | 定義場所 |
|---|---|
| `AccountId` | `domain/account/model.rs` |
| `CommunityId` | `domain/community/model.rs` |
| `MemberId` | `domain/community/member.rs` |
| `EventId` | `domain/event/model.rs` |

エンティティのフィールド（`CommunityMember.community_id: CommunityId` / `account_id: AccountId` など）、リポジトリ trait の引数、Action の command、ドメインイベントのペイロードはすべて newtype。`find_membership(&CommunityId, &AccountId)` の引数を入れ替えるとコンパイルエラーになる。

## ID の流れ

- **発行**: controller が `CommunityId::new(new_id())` のように UUID v4（`app/http/controllers/mod.rs` の `new_id`）を包んで command に渡す（Action 内では生成しない）
- **外部入力**: path の ID は FormRequest が `RequestInput::uuid_param` で 8-4-4-4-12 の 16 進を検証してから包む（違反は 400 `VALIDATION_ERROR`）。`CommunityRequest { community_id: CommunityId }` / `MemberRequest { community_id, member_id }`
- **出力**: Resource が `to_string()` で文字列に戻す（`AccountResource` / `MemberResource` など）
- **DB**: ID 列は TEXT。アダプタが `as_str()` で bind し、行から `XxxId::new(row.id)` で復元する。外部キーは `foreign_keys(true)` で有効

## 値オブジェクト（Email）

ID 以外の型付き値として `domain/account/email.rs` の `Email` がある。`Email::parse` が形式検査（空白なし・`@` は 1 つ・ドメインにドット・254 文字以内）と ASCII の小文字化を行い、失敗は `InvalidEmail`。DB から復元するときは `Email::from_trusted`。FormRequest の `required_email` がこれを呼ぶ。

## 注意

- `new` は検証しない（どんな文字列でも包める）。UUID 形式の保証は境界（FormRequest）の責務
- 列挙値の型安全は別パターン: [Schema-derived Types](schema-derived-types.md)

## 関連

- [Laravel 風構成](laravel-style-layout.md) / [リポジトリはポート](repository-port.md)
