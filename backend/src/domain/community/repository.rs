use std::future::Future;

use chrono::{DateTime, Utc};

use super::{
    Community, CommunityCategory, CommunityId, CommunityMember, CommunityVisibility, MemberId,
    MemberRole, MemberStatus,
};
use crate::domain::account::AccountId;
use crate::domain::shared::{Page, Paginated, RepositoryError};

/// 一覧の絞り込み条件
#[derive(Debug, Clone, Default)]
pub struct CommunityFilter {
    pub category: Option<CommunityCategory>,
    pub visibility: Option<CommunityVisibility>,
    /// 指定時はこのアカウントが ACTIVE メンバーのコミュニティに限る
    pub member_account_id: Option<AccountId>,
}

/// コミュニティの永続化ポート
pub trait CommunityRepository: Send + Sync {
    fn find_by_id(
        &self,
        id: &CommunityId,
    ) -> impl Future<Output = Result<Option<Community>, RepositoryError>> + Send;

    fn find_by_name(
        &self,
        name: &str,
    ) -> impl Future<Output = Result<Option<Community>, RepositoryError>> + Send;

    /// コミュニティとオーナーメンバーを 1 トランザクションで保存する
    fn save_with_owner(
        &self,
        community: &Community,
        owner: &CommunityMember,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// 作成日時の降順
    fn paginate(
        &self,
        filter: &CommunityFilter,
        page: Page,
    ) -> impl Future<Output = Result<Paginated<Community>, RepositoryError>> + Send;

    fn count_owned_by(
        &self,
        account_id: &AccountId,
    ) -> impl Future<Output = Result<i64, RepositoryError>> + Send;
}

/// メンバー一覧の Read モデル（アカウント名を結合済み）
#[derive(Debug, Clone, PartialEq)]
pub struct MemberListing {
    pub id: MemberId,
    pub community_id: CommunityId,
    pub account_id: AccountId,
    pub account_name: String,
    pub role: MemberRole,
    pub status: MemberStatus,
    pub created_at: DateTime<Utc>,
}

/// コミュニティメンバーの永続化ポート
pub trait CommunityMemberRepository: Send + Sync {
    fn find_by_id(
        &self,
        id: &MemberId,
    ) -> impl Future<Output = Result<Option<CommunityMember>, RepositoryError>> + Send;

    fn find_membership(
        &self,
        community_id: &CommunityId,
        account_id: &AccountId,
    ) -> impl Future<Output = Result<Option<CommunityMember>, RepositoryError>> + Send;

    fn save(
        &self,
        member: &CommunityMember,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn delete(&self, id: &MemberId) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// 既定は ACTIVE のみ。`include_pending` なら承認待ちも含め、PENDING を先頭に並べる
    /// （同じ状態の中は作成日時の昇順。審査対象がページングで埋もれないように）。
    fn paginate_listings(
        &self,
        community_id: &CommunityId,
        include_pending: bool,
        page: Page,
    ) -> impl Future<Output = Result<Paginated<MemberListing>, RepositoryError>> + Send;
}
