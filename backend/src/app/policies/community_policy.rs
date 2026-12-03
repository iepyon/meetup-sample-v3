use crate::app::exceptions::{ApiError, ApiResult};
use crate::domain::account::AccountId;
use crate::domain::community::{CommunityId, CommunityMemberRepository, MANAGER_ROLES};

/// コミュニティに対する操作の認可（Laravel の `CommunityPolicy` / `Gate::authorize` 相当）。
pub struct CommunityPolicy<'a, M> {
    pub members: &'a M,
}

impl<M: CommunityMemberRepository> CommunityPolicy<'_, M> {
    /// メンバー管理（参加申請の審査・イベント作成）: ACTIVE な OWNER / ADMIN のみ。
    /// 満たさなければ 403。コミュニティの存在有無も漏らさない（存在しなくても 403）。
    pub async fn authorize_manage(
        &self,
        community_id: &CommunityId,
        account_id: &AccountId,
    ) -> ApiResult<()> {
        let membership = self
            .members
            .find_membership(community_id, account_id)
            .await
            .map_err(|_| ApiError::internal())?;
        match membership {
            Some(member) if member.has_active_role(MANAGER_ROLES) => Ok(()),
            _ => Err(ApiError::forbidden()),
        }
    }
}
