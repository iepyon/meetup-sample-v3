---
type: domain
title: メンバーシップのロールと権限
description: 誰が何をできるか — OWNER/ADMIN/MEMBER の権限と PUBLIC/PRIVATE の違い（認可は CommunityPolicy、可視性は Community::is_visible_to）
tags: [business-rule, authorization, membership]
sources:
  - backend/src/app/policies/community_policy.rs
  - backend/src/app/http/middleware/authenticate.rs
  - backend/src/domain/community/member.rs
  - backend/src/domain/community/model.rs
  - backend/src/application/community/get_community.rs
  - backend/src/application/community/list_members.rs
  - backend/src/app/http/resources/member_resource.rs
  - docs/decision-logs/arch-20260419-validation-in-controllers.md
verified: ecbfc0a
---

# メンバーシップのロールと権限

「誰が何をできるか」の一覧。**認可は Action ではなく HTTP 層の Policy で行う**（[validation-in-controllers](../../../decision-logs/arch-20260419-validation-in-controllers.md)）。認証は `Auth::from_request`（必須なら `auth.authenticated()?` で 401、任意なら `auth.id()`）、ロール確認は `app/policies/community_policy.rs` の `CommunityPolicy::authorize_manage`（`CommunityMember::can_manage` = ACTIVE かつ OWNER / ADMIN。承認・拒否とイベント作成が使う）。ロール不足・PENDING・非メンバー・コミュニティ不在はいずれも 403 `FORBIDDEN`。

## 権限マトリクス

| 操作 | 未認証 | 認証済み非メンバー | MEMBER | ADMIN | OWNER |
|---|---|---|---|---|---|
| コミュニティ作成 | ✗ | ✓（上限 10） | ✓ | ✓ | ✓ |
| コミュニティ一覧 | ✓（PUBLIC のみ） | ✓（PUBLIC のみ。`member=me` で所属分） | ✓ | ✓ | ✓ |
| PUBLIC コミュニティ閲覧 | ✓ | ✓ | ✓ | ✓ | ✓ |
| PRIVATE コミュニティ閲覧 | ✗（NotFound） | ✗（NotFound） | ✓ | ✓ | ✓ |
| 参加申請 | ✗ | ✓（重複禁止） | —（既メンバー） | — | — |
| メンバー承認・拒否 | ✗ | ✗ | ✗ | ✓ | ✓ |
| イベント作成 | ✗ | ✗ | ✗ | ✓ | ✓ |
| 脱退 | ✗ | — | ✓ | ✓ | **✗（OwnerCannotLeave）** |

表の「MEMBER / ADMIN / OWNER」は ACTIVE の場合。PENDING（承認待ち）はロールにかかわらず権限を持たず、PRIVATE では非メンバーと同じく NotFound になる（`can_manage` / `is_visible_to` が ACTIVE を要求）。

## PUBLIC / PRIVATE の違い

- **参加時の初期 status**: PUBLIC = `ACTIVE`（即参加）、PRIVATE = `PENDING`（承認待ち）。`Community::admit` が分岐（[CommunityMember](community-member.md)）
- **閲覧**: PRIVATE は ACTIVE メンバー以外に存在自体を秘匿し `CommunityNotFound` を返す（403 ではない）。強制ポイントは `Community::is_visible_to` で、詳細（`GetCommunity`）・メンバー一覧（`ListMembers`）・イベント一覧（`ListEvents` が `GetCommunity` を再利用）が同じ規則を使う
- **一覧**: `GET /communities` は PUBLIC のみ。PRIVATE が出るのは `?member=me` の本人の所属分だけ
- **発行イベント**: PUBLIC 参加 = `MemberJoined`、PRIVATE 参加 = `MemberApplicationSubmitted`（[ドメインイベント](../domain-events.md)）

## ロールの意味

- `OWNER` — 作成者。コミュニティ作成時に自動生成され、脱退不可・拒否不可
- `ADMIN` — 承認・拒否・イベント作成が可能（ADMIN を付与する API は未実装）
- `MEMBER` — 一般メンバー（参加時の既定ロール）

## メンバー一覧の情報露出

Action `ListMembers`（Read モデル）は次を守る。応答は `MemberListingResource`。

- `accountId` は **閲覧者が ACTIVE メンバーのときだけ**含める（`MemberListItem.expose_account_id` → `skip_serializing_if`。列挙による相関分析を防ぐ）。`accountName` は常に含む
- 承認待ち（PENDING）の行は**申請を審査できる閲覧者（ACTIVE な OWNER / ADMIN）にだけ**含め、先頭に並べる（`paginate_listings(.., include_pending, ..)`）。それ以外の閲覧者には ACTIVE のみ
- PRIVATE のメンバー一覧は ACTIVE メンバー以外には 404
