---
type: domain
title: CommunityMember 集約
description: コミュニティへの所属。role（OWNER/ADMIN/MEMBER）と status（PENDING/ACTIVE）を持ち、承認・拒否・脱退の不変条件は MembershipError で表す
tags: [aggregate, community, membership]
sources:
  - backend/src/domain/community/member.rs
  - backend/src/domain/community/model.rs
  - backend/src/domain/community/errors.rs
  - backend/src/application/community/join_community.rs
  - backend/src/application/community/leave_community.rs
  - backend/src/application/community/approve_member.rs
  - backend/src/application/community/reject_member.rs
  - backend/src/application/community/review.rs
  - backend/src/infrastructure/persistence/community_member_repository.rs
  - backend/database/migrations/20261203000000_create_initial_tables.sql
verified: 275bb32
---

# CommunityMember 集約

アカウントとコミュニティの所属関係。コードは `domain/community/member.rs`。

## フィールド（`CommunityMember`）

| フィールド | 型 | 制約 |
|---|---|---|
| id | `MemberId` | UUID |
| community_id | `CommunityId` | `communities.id` への外部キー |
| account_id | `AccountId` | `accounts.id` への外部キー |
| role | `MemberRole` | `OWNER` \| `ADMIN` \| `MEMBER` |
| status | `MemberStatus` | `PENDING` \| `ACTIVE` |
| created_at | `DateTime<Utc>` | — |

## factory・遷移メソッド

- `Community::admit(&self, account_id, member_id, now) -> CommunityMember`（`model.rs`）— `role=MEMBER` で生成。PUBLIC なら `status=ACTIVE`（即参加）、PRIVATE なら `status=PENDING`（承認待ち）。`Result` を返さない
- `approve(&self) -> Result<Self, MembershipError>` — `PENDING → ACTIVE`。すでに ACTIVE なら `AlreadyActive`
- `ensure_can_leave(&self) -> Result<(), MembershipError>` — OWNER は `OwnerCannotLeave`
- `ensure_rejectable(&self) -> Result<(), MembershipError>` — OWNER は `CannotRejectOwner`、PENDING 以外は `NotPending`
- 問い合わせ: `is_active` / `has_active_role(&[MemberRole])` / `can_review_applications`（ACTIVE な OWNER / ADMIN）。`MANAGER_ROLES = [Owner, Admin]`

## 状態遷移

```
（PUBLIC 参加）────────────► ACTIVE
（PRIVATE 参加）─► PENDING ─approve()─► ACTIVE
```

**注意（非対称）**: 承認（approve）は status 更新だが、**拒否（reject）と脱退（leave）は状態遷移ではなくレコードの物理削除**（Action `RejectMember` / `LeaveCommunity` が `CommunityMemberRepository::delete` を呼ぶ。集約側は `ensure_*` で前提条件を検査するだけ）。

## 不変条件・業務ルール

- **重複参加禁止**: 既存 membership があれば `JoinCommunityError::AlreadyMember`（409）— 強制ポイント: Action `JoinCommunity` の `find_membership` + **DB 複合 unique 制約**（`UNIQUE (community_id, account_id)`。保存時の `UniqueViolation` も同エラーにマップ）の二重
- **OWNER は脱退不可**（422 `OWNER_CANNOT_LEAVE`）— 強制ポイント: `ensure_can_leave`
- **拒否できるのは PENDING のみ・OWNER は拒否不可**（422 `MEMBER_NOT_PENDING` / `CANNOT_REJECT_OWNER`。ACTIVE メンバーの除名は別の操作として未実装）— 強制ポイント: `ensure_rejectable`
- **ACTIVE は再承認不可**（422 `MEMBER_ALREADY_ACTIVE`）— 強制ポイント: `approve`
- **越権防止**: approve/reject は対象メンバーが URL の communityId に属するか照合（不一致は `MemberNotFound`）— 強制ポイント: `application/community/review.rs` の `find_review_target`
- **メンバー ID 指定の脱退は本人のメンバー ID のみ**（他人の ID は存在も区別せず `MemberNotFound`）— 強制ポイント: Action `LeaveCommunity`
- 誰が approve/reject できるか（認可）は `CommunityPolicy::authorize_manage` で強制 — [メンバーシップのルール](membership-rules.md) 参照
- role / status の値域: **DB CHECK 制約**。status の既定は `PENDING`

## 現状の実装

- **実装済み**: 参加・承認・拒否・脱退・一覧（承認待ちは審査できる閲覧者にだけ含める）
- **未実装**: ACTIVE メンバーの除名・ロール変更（ADMIN への昇格）の API。テストではファクトリが DB を直接更新している（`tests/support/factories.rs` の `promote_to_admin`）

## 関連

- [Community 集約](community.md) / [ドメインイベント](../domain-events.md) / [用語集](../glossary.md)
