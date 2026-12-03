use super::review::{ReviewMemberCommand, ReviewMemberError, find_review_target};
use crate::domain::community::{
    CommunityDomainEvent, CommunityMember, CommunityMemberRepository, CommunityRepository,
    MembershipChanged,
};
use crate::domain::shared::EventDispatcher;

pub type ApproveMemberError = ReviewMemberError;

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

        let approved = target.approve().map_err(ReviewMemberError::Membership)?;
        self.members.save(&approved).await?;
        self.events.dispatch(&CommunityDomainEvent::MemberApproved(
            MembershipChanged::of(&approved, command.now),
        ));
        Ok(approved)
    }
}
