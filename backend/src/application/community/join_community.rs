use chrono::{DateTime, Utc};

use crate::domain::account::AccountId;
use crate::domain::community::{
    CommunityDomainEvent, CommunityId, CommunityMember, CommunityMemberRepository,
    CommunityRepository, MemberId, MembershipChanged,
};
use crate::domain::shared::{EventDispatcher, RepositoryError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinCommunityError {
    CommunityNotFound,
    AlreadyMember,
    Internal,
}

crate::application::internal_on_repository_error!(JoinCommunityError);

pub struct JoinCommunityCommand {
    pub community_id: CommunityId,
    pub account_id: AccountId,
    pub member_id: MemberId,
    pub now: DateTime<Utc>,
}

/// 参加: PUBLIC → ACTIVE（MemberJoined）、PRIVATE → PENDING（MemberApplicationSubmitted）
pub struct JoinCommunity<'a, C, M> {
    pub communities: &'a C,
    pub members: &'a M,
    pub events: &'a EventDispatcher<CommunityDomainEvent>,
}

impl<C: CommunityRepository, M: CommunityMemberRepository> JoinCommunity<'_, C, M> {
    pub async fn execute(
        &self,
        command: JoinCommunityCommand,
    ) -> Result<CommunityMember, JoinCommunityError> {
        let community = self
            .communities
            .find_by_id(&command.community_id)
            .await?
            .ok_or(JoinCommunityError::CommunityNotFound)?;
        let existing = self
            .members
            .find_membership(&command.community_id, &command.account_id)
            .await?;
        if existing.is_some() {
            return Err(JoinCommunityError::AlreadyMember);
        }

        let member = community.admit(command.account_id, command.member_id, command.now);
        self.members.save(&member).await.map_err(|e| match e {
            RepositoryError::UniqueViolation => JoinCommunityError::AlreadyMember,
            RepositoryError::Unavailable => JoinCommunityError::Internal,
        })?;

        let payload = MembershipChanged::of(&member, command.now);
        self.events.dispatch(&if community.is_public() {
            CommunityDomainEvent::MemberJoined(payload)
        } else {
            CommunityDomainEvent::MemberApplicationSubmitted(payload)
        });
        Ok(member)
    }
}
