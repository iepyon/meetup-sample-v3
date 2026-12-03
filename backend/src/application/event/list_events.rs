use crate::application::community::{GetCommunity, GetCommunityError};
use crate::domain::account::AccountId;
use crate::domain::community::{CommunityId, CommunityMemberRepository, CommunityRepository};
use crate::domain::event::{Event, EventRepository};
use crate::domain::shared::{Page, Paginated};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListEventsError {
    CommunityNotFound,
    Internal,
}

crate::application::internal_on_repository_error!(ListEventsError);

impl From<GetCommunityError> for ListEventsError {
    fn from(error: GetCommunityError) -> Self {
        match error {
            GetCommunityError::CommunityNotFound => Self::CommunityNotFound,
            GetCommunityError::Internal => Self::Internal,
        }
    }
}

/// イベント一覧。コミュニティ詳細と同じ可視性規則を適用し（閲覧不可なら CommunityNotFound）、
/// DRAFT は作成者にだけ含める。
pub struct ListEvents<'a, C, M, E> {
    pub communities: &'a C,
    pub members: &'a M,
    pub events: &'a E,
}

impl<C, M, E> ListEvents<'_, C, M, E>
where
    C: CommunityRepository,
    M: CommunityMemberRepository,
    E: EventRepository,
{
    pub async fn execute(
        &self,
        community_id: &CommunityId,
        viewer: Option<&AccountId>,
        page: Page,
    ) -> Result<Paginated<Event>, ListEventsError> {
        GetCommunity {
            communities: self.communities,
            members: self.members,
        }
        .execute(community_id, viewer)
        .await?;
        Ok(self
            .events
            .paginate_for_community(community_id, viewer, page)
            .await?)
    }
}
