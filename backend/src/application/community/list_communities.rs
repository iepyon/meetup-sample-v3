use crate::domain::account::AccountId;
use crate::domain::community::{
    Community, CommunityCategory, CommunityFilter, CommunityRepository, CommunityVisibility,
};
use crate::domain::shared::{Page, Paginated};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListCommunitiesError {
    Internal,
}

crate::application::internal_on_repository_error!(ListCommunitiesError);

pub struct ListCommunitiesQuery {
    pub category: Option<CommunityCategory>,
    /// 指定時はそのアカウントが所属するコミュニティ（PRIVATE を含む）、未指定時は PUBLIC のみ
    pub member_of: Option<AccountId>,
    pub page: Page,
}

/// コミュニティ一覧
pub struct ListCommunities<'a, C> {
    pub communities: &'a C,
}

impl<C: CommunityRepository> ListCommunities<'_, C> {
    pub async fn execute(
        &self,
        query: ListCommunitiesQuery,
    ) -> Result<Paginated<Community>, ListCommunitiesError> {
        let visibility = query
            .member_of
            .is_none()
            .then_some(CommunityVisibility::Public);
        let filter = CommunityFilter {
            category: query.category,
            visibility,
            member_account_id: query.member_of,
        };
        Ok(self.communities.paginate(&filter, query.page).await?)
    }
}
