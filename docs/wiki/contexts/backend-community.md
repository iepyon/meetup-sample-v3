---
type: context
title: community (backend)
description: コミュニティ作成・閲覧とメンバーシップ管理（参加・脱退・承認・拒否）。Action 構造体 + CommunityPolicy、メンバー一覧は Read モデル
tags: [backend, community, membership]
sources:
  - backend/src/routes/api.rs
  - backend/src/app/http/controllers/community_controller.rs
  - backend/src/app/http/controllers/community_member_controller.rs
  - backend/src/app/http/controllers/member_application_controller.rs
  - backend/src/app/http/requests/community.rs
  - backend/src/app/http/resources/community_resource.rs
  - backend/src/app/http/resources/member_resource.rs
  - backend/src/app/policies/community_policy.rs
  - backend/src/application/community
  - backend/src/domain/community
  - backend/src/infrastructure/persistence/community_repository.rs
  - backend/src/infrastructure/persistence/community_member_repository.rs
  - docs/decision-logs/arch-20261203-laravel-style-ddd-layout.md
verified: 275bb32
---

# community (backend)

コミュニティの作成・閲覧とメンバーシップ管理を担う中核 bounded context。層の構成は [Laravel 風構成](../patterns/laravel-style-layout.md)。

## エンドポイント（ルートは `routes/api.rs`）

| メソッド | パス | controller::関数 | FormRequest | 認証 / 認可 | 内容 |
|---|---|---|---|---|---|
| GET | /communities | `community_controller::index` | `IndexCommunityRequest` | 任意（`member=me` のときだけ `authenticated()?`） | 一覧（`category` / `member=me` / `limit` / `offset`）。`member=me` 以外は **PUBLIC のみ** |
| POST | /communities | `community_controller::store` | `StoreCommunityRequest` | 必須 | 作成（201。検証 400 → 認証 401 の順） |
| GET | /communities/{id} | `community_controller::show` | `CommunityRequest` | 任意（`auth.id()`） | 詳細（PRIVATE は ACTIVE メンバーのみ。それ以外は 404） |
| GET | /communities/{id}/members | `community_member_controller::index` | `IndexMemberRequest` | 任意 | メンバー一覧（Read モデル） |
| POST | /communities/{id}/members | `community_member_controller::store` | `CommunityRequest` | 必須 | 参加（201） |
| DELETE | /communities/{id}/members/me | `community_member_controller::destroy_me` | `CommunityRequest` | 必須 | 自分の脱退 |
| DELETE | /communities/{id}/members/{memberId} | `community_member_controller::destroy` | `MemberRequest` | 必須 | メンバー ID 指定の脱退（本人のメンバー ID のみ有効） |
| PATCH | /communities/{id}/members/{memberId}/approve | `member_application_controller::approve` | `MemberRequest` | 必須 + `CommunityPolicy::authorize_manage` | 承認 |
| PATCH | /communities/{id}/members/{memberId}/reject | `member_application_controller::reject` | `MemberRequest` | 必須 + `CommunityPolicy::authorize_manage` | 拒否（204） |

path の `{id}` / `{memberId}` は FormRequest の `uuid_param` で UUID 形式を検証し（違反は 400 `VALIDATION_ERROR`）、`CommunityId` / `MemberId` に包む。

## Action（application/community/）

1 ユースケース = 1 構造体で、依存（ポートと `EventDispatcher`）をフィールドに持ち `execute` で調整だけを行う。

| Action | フィールド | 内容 |
|---|---|---|
| `CreateCommunity` | `communities`, `events` | 上限 `MAX_COMMUNITIES_PER_ACCOUNT = 10`（`count_owned_by`）→ 名前重複（`find_by_name`）→ `Community::create` → `save_with_owner` → `CommunityCreated`。上限チェックを先に行う（上限到達後に名前の存在確認だけを試せないように） |
| `GetCommunity` | `communities`, `members` | PUBLIC はそのまま。PRIVATE は `find_membership` → `Community::is_visible_to` で判定し、不可なら `CommunityNotFound` |
| `ListCommunities` | `communities` | `ListCommunitiesQuery { category, member_of, page }`。`member_of` 未指定なら `CommunityFilter.visibility = Public` |
| `JoinCommunity` | `communities`, `members`, `events` | 既存 membership で `AlreadyMember` → `community.admit(..)` → `save` → PUBLIC は `MemberJoined`、PRIVATE は `MemberApplicationSubmitted` |
| `LeaveCommunity` | `communities`, `members`, `events` | 本人の membership を取得（`member_id` 指定時は一致を照合、違えば `MemberNotFound`）→ `ensure_can_leave` → `delete` → `MemberLeft` |
| `ApproveMember` / `RejectMember` | `communities`, `members`, `events` | `review.rs` の `find_review_target`（対象が URL のコミュニティに属するか照合）→ `approve()` / `ensure_rejectable()` → `save` / `delete` → `MemberApproved` / `MemberRejected` |
| `ListMembers` | `communities`, `members` | 可視性判定（`GetCommunity` と同じ規則）→ `paginate_listings`。PENDING は審査できる閲覧者（`can_review_applications`）にだけ含め、`MemberListItem.expose_account_id` は閲覧者が ACTIVE メンバーのときだけ真 |

承認・拒否の入力は `ReviewMemberCommand { community_id, member_id, now }`。審査権限は呼び出し側（Policy）で確認済みである前提。

## 認可（app/policies/community_policy.rs）

`CommunityPolicy { members }.authorize_manage(&community_id, &account_id)` — `find_membership` の結果が `has_active_role(MANAGER_ROLES)`（ACTIVE な OWNER / ADMIN）でなければ 403 `FORBIDDEN`。非メンバー・ロール不足・PENDING・コミュニティ不在を区別しない（存在を漏らさない）。承認・拒否（`member_application_controller::authorize_review`）とイベント作成（[event](backend-event.md)）が使う。

## ドメインイベント（発行のみ、リスナーゼロ）

`state.community_events()`（`EventDispatcher<CommunityDomainEvent>`）を各 Action の `events` に渡す。`CommunityDomainEvent`（`domain/community/events.rs`）= `CommunityCreated` / `MemberJoined` / `MemberApplicationSubmitted` / `MemberLeft` / `MemberApproved` / `MemberRejected`。メンバーシップ系は共通ペイロード `MembershipChanged`。詳細は [Event Bus](../patterns/event-bus.md)。

## 特記

- **メンバー一覧は SQL で名前を JOIN した Read モデル**（`CommunityMemberRepository::paginate_listings` → `MemberListing`）。PENDING を先頭、同じ状態の中は作成日時の昇順（審査対象がページングで埋もれないように）。応答は `MemberListingResource`（`accountId` は `skip_serializing_if`）
- 一覧の `paginate` は `QueryBuilder` で条件を組み立て、値はすべて `push_bind`。作成日時の降順
- 依存方向 event → community: `ListEvents` が `GetCommunity` を、event の controller が `CommunityPolicy` を再利用する

## 関連

- [Community 集約](../domain/community/community.md) / [CommunityMember 集約](../domain/community/community-member.md) / [ロールと権限](../domain/community/membership-rules.md)
- frontend 側: [community (frontend)](frontend-community.md)
