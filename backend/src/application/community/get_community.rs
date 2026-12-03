use crate::domain::account::AccountId;
use crate::domain::community::{
    Community, CommunityId, CommunityMemberRepository, CommunityRepository,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GetCommunityError {
    CommunityNotFound,
    Internal,
}

crate::application::internal_on_repository_error!(GetCommunityError);

/// コミュニティ取得。閲覧できないもの（PRIVATE の非 ACTIVE メンバー）は存在を漏らさず NotFound にする。
pub struct GetCommunity<'a, C, M> {
    pub communities: &'a C,
    pub members: &'a M,
}

impl<C: CommunityRepository, M: CommunityMemberRepository> GetCommunity<'_, C, M> {
    pub async fn execute(
        &self,
        id: &CommunityId,
        viewer: Option<&AccountId>,
    ) -> Result<Community, GetCommunityError> {
        let community = self
            .communities
            .find_by_id(id)
            .await?
            .ok_or(GetCommunityError::CommunityNotFound)?;
        if community.is_public() {
            return Ok(community);
        }
        let membership = match viewer {
            Some(account_id) => self.members.find_membership(id, account_id).await?,
            None => None,
        };
        if community.is_visible_to(membership.as_ref()) {
            Ok(community)
        } else {
            Err(GetCommunityError::CommunityNotFound)
        }
    }
}
