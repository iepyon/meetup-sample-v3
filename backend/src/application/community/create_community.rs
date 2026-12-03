use chrono::{DateTime, Utc};

use crate::domain::account::AccountId;
use crate::domain::community::{
    Community, CommunityCategory, CommunityDomainEvent, CommunityId, CommunityMember,
    CommunityRepository, CommunityVisibility, MemberId, NewCommunity,
};
use crate::domain::shared::{EventDispatcher, RepositoryError};

/// 1 アカウントが作成（所有）できるコミュニティ数の上限
pub const MAX_COMMUNITIES_PER_ACCOUNT: i64 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateCommunityError {
    DuplicateCommunityName,
    TooManyCommunities,
    Internal,
}

crate::application::internal_on_repository_error!(CreateCommunityError);

pub struct CreateCommunityCommand {
    pub id: CommunityId,
    pub owner_member_id: MemberId,
    pub account_id: AccountId,
    pub name: String,
    pub description: Option<String>,
    pub category: CommunityCategory,
    pub visibility: CommunityVisibility,
    pub now: DateTime<Utc>,
}

/// コミュニティ作成: 上限・名前重複の確認 → 生成（オーナー付き）→ 保存 → CommunityCreated
pub struct CreateCommunity<'a, C> {
    pub communities: &'a C,
    pub events: &'a EventDispatcher<CommunityDomainEvent>,
}

impl<C: CommunityRepository> CreateCommunity<'_, C> {
    pub async fn execute(
        &self,
        command: CreateCommunityCommand,
    ) -> Result<(Community, CommunityMember), CreateCommunityError> {
        // 上限チェックを先に行う（上限到達後も名前の存在確認だけを無制限に試せないように）
        let owned = self.communities.count_owned_by(&command.account_id).await?;
        if owned >= MAX_COMMUNITIES_PER_ACCOUNT {
            return Err(CreateCommunityError::TooManyCommunities);
        }
        if self
            .communities
            .find_by_name(&command.name)
            .await?
            .is_some()
        {
            return Err(CreateCommunityError::DuplicateCommunityName);
        }

        let (community, owner) = Community::create(NewCommunity {
            id: command.id,
            name: command.name,
            description: command.description,
            category: command.category,
            visibility: command.visibility,
            owner_account_id: command.account_id.clone(),
            owner_member_id: command.owner_member_id,
            now: command.now,
        });
        self.communities
            .save_with_owner(&community, &owner)
            .await
            .map_err(|e| match e {
                RepositoryError::UniqueViolation => CreateCommunityError::DuplicateCommunityName,
                RepositoryError::Unavailable => CreateCommunityError::Internal,
            })?;

        self.events
            .dispatch(&CommunityDomainEvent::CommunityCreated {
                community_id: community.id.clone(),
                account_id: command.account_id,
                name: community.name.clone(),
                occurred_at: command.now,
            });
        Ok((community, owner))
    }
}
