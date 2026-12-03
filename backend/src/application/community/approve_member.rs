use super::review::{ReviewMemberCommand, ReviewTargetError, find_review_target};
use crate::domain::community::{
    CommunityDomainEvent, CommunityMember, CommunityMemberRepository, CommunityRepository,
    MembershipChanged, MembershipError,
};
use crate::domain::shared::EventDispatcher;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApproveMemberError {
    CommunityNotFound,
    MemberNotFound,
    Membership(MembershipError),
    Internal,
}

crate::application::internal_on_repository_error!(ApproveMemberError);

impl From<ReviewTargetError> for ApproveMemberError {
    fn from(error: ReviewTargetError) -> Self {
        match error {
            ReviewTargetError::CommunityNotFound => Self::CommunityNotFound,
            ReviewTargetError::MemberNotFound => Self::MemberNotFound,
            ReviewTargetError::Internal => Self::Internal,
        }
    }
}

/// 承認: PENDING → ACTIVE → MemberApproved
pub struct ApproveMember<'a, C, M> {
    pub communities: &'a C,
    pub members: &'a M,
    pub events: &'a EventDispatcher<CommunityDomainEvent>,
}

impl<C: CommunityRepository, M: CommunityMemberRepository> ApproveMember<'_, C, M> {
    pub async fn execute(
        &self,
        command: ReviewMemberCommand,
    ) -> Result<CommunityMember, ApproveMemberError> {
        let target = find_review_target(self.communities, self.members, &command).await?;

        let approved = target.approve().map_err(ApproveMemberError::Membership)?;
        self.members.save(&approved).await?;
        self.events.dispatch(&CommunityDomainEvent::MemberApproved(
            MembershipChanged::of(&approved, command.now),
        ));
        Ok(approved)
    }
}
