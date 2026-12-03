use crate::domain::community::{
    CommunityDomainEvent, CommunityMemberRepository, CommunityRepository, MembershipChanged,
};
use crate::domain::shared::EventDispatcher;

use super::review::{ReviewMemberCommand, ReviewMemberError, find_review_target};

pub type RejectMemberError = ReviewMemberError;

/// 拒否: 承認待ちの申請を削除する → MemberRejected
pub struct RejectMember<'a, C, M> {
    pub communities: &'a C,
    pub members: &'a M,
    pub events: &'a EventDispatcher<CommunityDomainEvent>,
}

impl<C: CommunityRepository, M: CommunityMemberRepository> RejectMember<'_, C, M> {
    pub async fn execute(&self, command: ReviewMemberCommand) -> Result<(), RejectMemberError> {
        let target = find_review_target(self.communities, self.members, &command).await?;
        target
            .ensure_rejectable()
            .map_err(ReviewMemberError::Membership)?;

        self.members.delete(&target.id).await?;
        self.events.dispatch(&CommunityDomainEvent::MemberRejected(
            MembershipChanged::of(&target, command.now),
        ));
        Ok(())
    }
}
