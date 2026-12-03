---
type: domain
title: Community 集約
description: コミュニティ本体。作成時にオーナーメンバーを同時生成、カテゴリと公開設定を持つ
tags: [aggregate, community]
sources:
  - backend/src/domain/community/model.rs
  - backend/src/domain/community/repository.rs
  - backend/src/application/community/create_community.rs
  - backend/src/application/community/get_community.rs
  - backend/src/application/community/list_communities.rs
  - backend/src/app/http/requests/community.rs
  - backend/src/infrastructure/persistence/community_repository.rs
  - backend/database/migrations/20261203000000_create_initial_tables.sql
verified: 275bb32
---

# Community 集約

Meetup コミュニティ本体。コードは `domain/community/model.rs`。

## フィールド（`Community`）

| フィールド | 型 | 制約 |
|---|---|---|
| id | `CommunityId` | UUID |
| name | `String` | 1〜100 文字（`StoreCommunityRequest` の `required_string`） |
| description | `Option<String>` | 最大 1000 文字・nullable（`optional_nullable_string`） |
| category | `CommunityCategory` | `TECH` \| `BUSINESS` \| `HOBBY` |
| visibility | `CommunityVisibility` | `PUBLIC` \| `PRIVATE`（作成後は不変の分類） |
| created_at / updated_at | `DateTime<Utc>` | — |

## factory・メソッド

- `Community::create(NewCommunity) -> (Community, CommunityMember)` — **Community とオーナー [CommunityMember](community-member.md) を同時生成**して返す（`Result` を返さない）。オーナーは `role=OWNER`, `status=ACTIVE`。`NewCommunity` は `owner_account_id` / `owner_member_id` / `now` を含む
- `admit(&self, account_id, member_id, now) -> CommunityMember` — 参加者を生成（[CommunityMember](community-member.md)）
- `is_public(&self)` / `is_visible_to(&self, Option<&CommunityMember>)` — PUBLIC は誰でも、PRIVATE は ACTIVE メンバーのみ閲覧可
- 状態遷移メソッドはなし（visibility は生成時に決まる分類）

## 不変条件・業務ルール

- **名前の一意性**: 同名コミュニティは `CreateCommunityError::DuplicateCommunityName`（409）— 強制ポイント: Action `CreateCommunity` の `find_by_name` + **DB unique 制約**（`name TEXT NOT NULL UNIQUE`。保存時の `UniqueViolation` も同エラーにマップ）の二重
- **作成上限**: 1 アカウント `MAX_COMMUNITIES_PER_ACCOUNT = 10` まで（自分が OWNER の所属数 = `count_owned_by`）。超過は `TooManyCommunities`（422）— 強制ポイント: Action `CreateCommunity` のカウントチェックのみ（**DB 制約なし**。同時リクエストでは破れうる）。名前確認より先に行う
- **オーナーの同時生成**: Community 作成は必ずオーナーメンバーを伴う — 強制ポイント: `Community::create`（Action 側では組み立てない）。保存は `CommunityRepository::save_with_owner` が 1 トランザクションで行う
- **PRIVATE の存在秘匿**: ACTIVE メンバー以外（未認証・非メンバー・PENDING）には 403 ではなく `GetCommunityError::CommunityNotFound`（404）— 強制ポイント: `Community::is_visible_to` を使う Action `GetCommunity`（`ListMembers` / `ListEvents` も同じ規則）。詳細は [メンバーシップのルール](membership-rules.md)
- **一覧は PUBLIC のみ**: `?member=me` なしの `GET /communities` は認証の有無にかかわらず PUBLIC だけ。`?member=me` は自分が ACTIVE メンバーのコミュニティ（PRIVATE 含む）— 強制ポイント: Action `ListCommunities` が組み立てる `CommunityFilter`（`visibility` / `member_account_id`）を `SqliteCommunityRepository::paginate` が SQL に反映（旧 TS 実装は repository が条件を無視して非公開も返していたバグがあり、Rust 移行で修正された。[rewrite-in-rust](../../../decision-logs/arch-20261127-rewrite-in-rust.md)）
- **category / visibility の値域**: FormRequest の `required_enum` + **DB CHECK 制約**
- 作成成功で `CommunityCreated` を dispatch（Action `CreateCommunity`。[ドメインイベント](../domain-events.md)）

## 関連

- [community (backend)](../../contexts/backend-community.md) / [用語集](../glossary.md)
