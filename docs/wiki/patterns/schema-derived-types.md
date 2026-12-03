---
type: pattern
title: Schema-derived Types（列挙型の単一定義）
description: 列挙値は string_enum! マクロの 1 箇所の定義から型・文字列定数・parse を導出する
tags: [type-safety, validation, core-pattern]
sources:
  - backend/src/domain/shared/macros.rs
  - backend/src/domain/community/model.rs
  - backend/src/domain/community/member.rs
  - backend/src/domain/event/model.rs
  - backend/src/app/http/requests/rules.rs
  - backend/database/migrations/20261203000000_create_initial_tables.sql
  - frontend/src/types.rs
  - docs/decision-logs/arch-20261127-rewrite-in-rust.md
verified: 275bb32
---

# Schema-derived Types（列挙型の単一定義）

TypeScript 実装では Zod スキーマを単一の真実として型・定数を導出していた。Rust 版に Zod は無く、**列挙値を `string_enum!` マクロ（backend の `domain/shared/macros.rs`）/ `api_enum!` マクロ（frontend）の 1 箇所で定義**し、そこから enum 型・文字列表現・パースを導出する。

## お手本（backend/src/domain/community/model.rs）

```
crate::string_enum!(
    /// コミュニティのカテゴリ
    CommunityCategory { Tech => "TECH", Business => "BUSINESS", Hobby => "HOBBY" }
);
```

マクロが生成するもの: `enum CommunityCategory`（`Copy` / `Eq` / `Hash`）、`ALL: &[&str]`（検証用の許容値一覧）、`as_str()`、`parse(&str) -> Option<Self>`、`Display`。同様に `CommunityVisibility`（`model.rs`）、`MemberRole` / `MemberStatus`（`domain/community/member.rs`）、`EventFormat` / `EventStatus`（`domain/event/model.rs`）。ID の newtype は兄弟マクロ `entity_id!`（[Branded Types](branded-types.md)）。

## 検証との接続

- FormRequest の入力検証は `required_enum(&body, "category", CommunityCategory::ALL)`（`app/http/requests/rules.rs`）で許容値を `ALL` から取り、`parse` で型に変換する。違反は 400 `VALIDATION_ERROR`
- DB のマイグレーション（`backend/database/migrations/20261203000000_create_initial_tables.sql`）にも同じ値の `CHECK` 制約があるが、**二重定義**（マクロと SQL は手で同期する）。値を追加するときは新しいマイグレーションと frontend の `api_enum!`（`frontend/src/types.rs`）も更新する
- 文字列リテラル（`"PUBLIC"` など）をロジックに直書きしない。`CommunityVisibility::Public` のようなバリアントを使う。SQL でも `MemberStatus::Active.as_str()` を bind する
- ドメイン制約（文字数・範囲）は FormRequest の `required_string(.., min, max)` / `required_int(.., min, max)` に書く。OpenAPI（`app/http/openapi.rs`）の `minLength` / `maximum` や `enum` は**手で複製**しているため、変更時は両方を更新する（[FormRequest 検証と手書き OpenAPI](openapi-driven-validation.md)）

## 関連

- [Readonly Interface](readonly-interface.md) — エンティティ型と遷移メソッド
- ドメイン制約の実際の値は [domain/](../domain/) の各集約ページ参照
