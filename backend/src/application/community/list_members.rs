use crate::domain::account::AccountId;
use crate::domain::community::{
    CommunityId, CommunityMemberRepository, CommunityRepository, MemberListing,
};
use crate::domain::shared::{Page, Paginated};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListMembersError {
    CommunityNotFound,
    Internal,
}

crate::application::internal_on_repository_error!(ListMembersError);

/// メンバー一覧の 1 行と、その閲覧者に公開してよい情報
#[derive(Debug, Clone, PartialEq)]
pub struct MemberListItem {
    pub listing: MemberListing,
    /// 閲覧者が ACTIVE メンバーの場合のみ accountId を公開する（列挙による相関分析を防ぐ）
    pub expose_account_id: bool,
}

/// メンバー一覧（Read モデル）。PUBLIC は誰でも、PRIVATE は ACTIVE メンバーのみ（それ以外は存在を漏らさず NotFound）。
/// 承認待ち（PENDING）は申請を審査できる閲覧者（ACTIVE な OWNER / ADMIN）にだけ含める。
pub struct ListMembers<'a, C, M> {
    pub communities: &'a C,
    pub members: &'a M,
}

impl<C: CommunityRepository, M: CommunityMemberRepository> ListMembers<'_, C, M> {
    pub async fn execute(
        &self,
        community_id: &CommunityId,
        viewer: Option<&AccountId>,
        page: Page,
    ) -> Result<Paginated<MemberListItem>, ListMembersError> {
        let community = self
            .communities
            .find_by_id(community_id)
            .await?
            .ok_or(ListMembersError::CommunityNotFound)?;
        let membership = match viewer {
            Some(account_id) => {
                self.members
                    .find_membership(community_id, account_id)
                    .await?
            }
            None => None,
        };
        if !community.is_visible_to(membership.as_ref()) {
            return Err(ListMembersError::CommunityNotFound);
        }

        let is_active_member = membership.as_ref().is_some_and(|m| m.is_active());
        let include_pending = membership
            .as_ref()
            .is_some_and(|m| m.can_review_applications());
        let listings = self
            .members
            .paginate_listings(community_id, include_pending, page)
            .await?;
        Ok(listings.map(|listing| MemberListItem {
            listing,
            expose_account_id: is_active_member,
        }))
    }
}
