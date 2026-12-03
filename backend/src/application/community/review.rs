//! 参加申請の審査（承認・拒否）に共通する入力と対象の取得

use chrono::{DateTime, Utc};

use crate::domain::community::{
    CommunityId, CommunityMember, CommunityMemberRepository, CommunityRepository, MemberId,
    MembershipError,
};

/// 審査の入力。審査権限は呼び出し側（Policy）で確認済みであること。
pub struct ReviewMemberCommand {
    pub community_id: CommunityId,
    pub member_id: MemberId,
    pub now: DateTime<Utc>,
}

/// 審査（承認・拒否）の失敗。承認と拒否で同じ分類を使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewMemberError {
    CommunityNotFound,
    MemberNotFound,
    Membership(MembershipError),
    Internal,
}

crate::application::internal_on_repository_error!(ReviewMemberError);

/// 当該コミュニティに所属する対象メンバーを取得する（他コミュニティのメンバー ID による越権操作を防ぐ）。
pub async fn find_review_target<C, M>(
    communities: &C,
    members: &M,
    command: &ReviewMemberCommand,
) -> Result<CommunityMember, ReviewMemberError>
where
    C: CommunityRepository,
    M: CommunityMemberRepository,
{
    communities
        .find_by_id(&command.community_id)
        .await?
        .ok_or(ReviewMemberError::CommunityNotFound)?;
    members
        .find_by_id(&command.member_id)
        .await?
        .filter(|m| m.community_id == command.community_id)
        .ok_or(ReviewMemberError::MemberNotFound)
}
