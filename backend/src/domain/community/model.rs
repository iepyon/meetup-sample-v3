use chrono::{DateTime, Utc};

use super::member::{CommunityMember, MemberId, MemberRole, MemberStatus};
use crate::domain::account::AccountId;

crate::entity_id!(
    /// コミュニティ ID
    CommunityId
);

crate::string_enum!(
    /// コミュニティのカテゴリ
    CommunityCategory { Tech => "TECH", Business => "BUSINESS", Hobby => "HOBBY" }
);
crate::string_enum!(
    /// 公開範囲。PRIVATE は ACTIVE メンバーにしか存在を見せない
    CommunityVisibility { Public => "PUBLIC", Private => "PRIVATE" }
);

/// コミュニティ集約
#[derive(Debug, Clone, PartialEq)]
pub struct Community {
    pub id: CommunityId,
    pub name: String,
    pub description: Option<String>,
    pub category: CommunityCategory,
    pub visibility: CommunityVisibility,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// コミュニティ作成の入力。ID と時刻は呼び出し側（controller）が与える。
pub struct NewCommunity {
    pub id: CommunityId,
    pub name: String,
    pub description: Option<String>,
    pub category: CommunityCategory,
    pub visibility: CommunityVisibility,
    pub owner_account_id: AccountId,
    pub owner_member_id: MemberId,
    pub now: DateTime<Utc>,
}

impl Community {
    /// コミュニティとオーナーメンバー（ACTIVE）を同時に生成する（ファクトリ）。
    /// 名前重複・作成数上限のような集約外の不変条件は UseCase が事前に確かめる。
    pub fn create(input: NewCommunity) -> (Self, CommunityMember) {
        let community = Self {
            id: input.id.clone(),
            name: input.name,
            description: input.description,
            category: input.category,
            visibility: input.visibility,
            created_at: input.now,
            updated_at: input.now,
        };
        let owner = CommunityMember {
            id: input.owner_member_id,
            community_id: input.id,
            account_id: input.owner_account_id,
            role: MemberRole::Owner,
            status: MemberStatus::Active,
            created_at: input.now,
        };
        (community, owner)
    }

    pub fn is_public(&self) -> bool {
        self.visibility == CommunityVisibility::Public
    }

    /// 参加: PUBLIC は即 ACTIVE、PRIVATE は承認待ち（PENDING）の申請になる。
    pub fn admit(
        &self,
        account_id: AccountId,
        member_id: MemberId,
        now: DateTime<Utc>,
    ) -> CommunityMember {
        let status = match self.visibility {
            CommunityVisibility::Public => MemberStatus::Active,
            CommunityVisibility::Private => MemberStatus::Pending,
        };
        CommunityMember {
            id: member_id,
            community_id: self.id.clone(),
            account_id,
            role: MemberRole::Member,
            status,
            created_at: now,
        }
    }

    /// 閲覧できるか。PUBLIC は誰でも、PRIVATE は ACTIVE メンバーのみ
    /// （承認待ちの申請者には見せない）。
    pub fn is_visible_to(&self, viewer: Option<&CommunityMember>) -> bool {
        self.is_public() || viewer.is_some_and(CommunityMember::is_active)
    }
}
