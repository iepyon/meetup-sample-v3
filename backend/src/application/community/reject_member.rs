use crate::domain::community::{
    CommunityDomainEvent, CommunityMemberRepository, CommunityRepository, MembershipChanged,
    MembershipError,
};
use crate::domain::shared::EventDispatcher;

use super::review::{ReviewMemberCommand, ReviewTargetError, find_review_target};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RejectMemberError {
    CommunityNotFound,
    MemberNotFound,
    Membership(MembershipError),
    Internal,
}

crate::application::internal_on_repository_error!(RejectMemberError);

impl From<ReviewTargetError> for RejectMemberError {
    fn from(error: ReviewTargetError) -> Self {
        match error {
            ReviewTargetError::CommunityNotFound => Self::CommunityNotFound,
            ReviewTargetError::MemberNotFound => Self::MemberNotFound,
            ReviewTargetError::Internal => Self::Internal,
        }
    }
}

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
            .map_err(RejectMemberError::Membership)?;

        self.members.delete(&target.id).await?;
        self.events.dispatch(&CommunityDomainEvent::MemberRejected(
            MembershipChanged::of(&target, command.now),
        ));
        Ok(())
    }
}
