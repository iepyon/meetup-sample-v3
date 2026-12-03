use chrono::{DateTime, Utc};

use super::errors::MembershipError;
use super::model::CommunityId;
use crate::domain::account::AccountId;

crate::entity_id!(
    /// コミュニティメンバー（所属関係）の ID
    MemberId
);

crate::string_enum!(
    /// メンバーのロール
    MemberRole { Owner => "OWNER", Admin => "ADMIN", Member => "MEMBER" }
);
crate::string_enum!(
    /// メンバーの状態。PRIVATE への参加申請は PENDING から始まる
    MemberStatus { Pending => "PENDING", Active => "ACTIVE" }
);

/// コミュニティとアカウントの所属関係
#[derive(Debug, Clone, PartialEq)]
pub struct CommunityMember {
    pub id: MemberId,
    pub community_id: CommunityId,
    pub account_id: AccountId,
    pub role: MemberRole,
    pub status: MemberStatus,
    pub created_at: DateTime<Utc>,
}

impl CommunityMember {
    pub fn is_active(&self) -> bool {
        self.status == MemberStatus::Active
    }

    /// コミュニティを管理できるか（参加申請の閲覧・審査、イベント作成）。
    /// ACTIVE な OWNER / ADMIN のみ。承認待ち（PENDING）はロールにかかわらず権限を持たない
    pub fn can_manage(&self) -> bool {
        self.is_active() && matches!(self.role, MemberRole::Owner | MemberRole::Admin)
    }

    /// 脱退できるか。オーナーは脱退できない（コミュニティが無主化するため）
    pub fn ensure_can_leave(&self) -> Result<(), MembershipError> {
        if self.role == MemberRole::Owner {
            return Err(MembershipError::OwnerCannotLeave);
        }
        Ok(())
    }

    /// 承認: PENDING → ACTIVE。既に ACTIVE ならエラー
    pub fn approve(&self) -> Result<Self, MembershipError> {
        if self.is_active() {
            return Err(MembershipError::AlreadyActive);
        }
        Ok(Self {
            status: MemberStatus::Active,
            ..self.clone()
        })
    }

    /// 参加申請の拒否（削除）ができるか。対象は承認待ち（PENDING）のみ。
    /// オーナーは拒否できない。ACTIVE メンバーの除名は別の操作として扱う。
    pub fn ensure_rejectable(&self) -> Result<(), MembershipError> {
        if self.role == MemberRole::Owner {
            return Err(MembershipError::CannotRejectOwner);
        }
        if self.status != MemberStatus::Pending {
            return Err(MembershipError::NotPending);
        }
        Ok(())
    }
}
