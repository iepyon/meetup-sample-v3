use chrono::{DateTime, Utc};

use crate::domain::account::AccountId;
use crate::domain::community::{
    CommunityDomainEvent, CommunityId, CommunityMemberRepository, CommunityRepository, MemberId,
    MembershipChanged, MembershipError,
};
use crate::domain::shared::EventDispatcher;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaveCommunityError {
    CommunityNotFound,
    MemberNotFound,
    Membership(MembershipError),
    Internal,
}

crate::application::internal_on_repository_error!(LeaveCommunityError);

pub struct LeaveCommunityCommand {
    pub community_id: CommunityId,
    pub account_id: AccountId,
    /// メンバー ID 指定で脱退する場合。本人の所属であることを照合する
    pub member_id: Option<MemberId>,
    pub now: DateTime<Utc>,
}

/// 脱退（オーナーは不可）→ MemberLeft
pub struct LeaveCommunity<'a, C, M> {
    pub communities: &'a C,
    pub members: &'a M,
    pub events: &'a EventDispatcher<CommunityDomainEvent>,
}

impl<C: CommunityRepository, M: CommunityMemberRepository> LeaveCommunity<'_, C, M> {
    pub async fn execute(&self, command: LeaveCommunityCommand) -> Result<(), LeaveCommunityError> {
        self.communities
            .find_by_id(&command.community_id)
            .await?
            .ok_or(LeaveCommunityError::CommunityNotFound)?;
        let member = self
            .members
            .find_membership(&command.community_id, &command.account_id)
            .await?
            .ok_or(LeaveCommunityError::MemberNotFound)?;
        // 他人のメンバー ID を指定しても脱退させない（存在も区別せず MemberNotFound）
        if command
            .member_id
            .as_ref()
            .is_some_and(|id| *id != member.id)
        {
            return Err(LeaveCommunityError::MemberNotFound);
        }
        member
            .ensure_can_leave()
            .map_err(LeaveCommunityError::Membership)?;

        self.members.delete(&member.id).await?;
        self.events
            .dispatch(&CommunityDomainEvent::MemberLeft(MembershipChanged::of(
                &member,
                command.now,
            )));
        Ok(())
    }
}
