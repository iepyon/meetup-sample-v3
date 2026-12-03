use std::future::Future;

use super::Event;
use crate::domain::account::AccountId;
use crate::domain::community::CommunityId;
use crate::domain::shared::{Page, Paginated, RepositoryError};

/// イベントの永続化ポート
pub trait EventRepository: Send + Sync {
    fn save(&self, event: &Event) -> impl Future<Output = Result<(), RepositoryError>> + Send;

    /// コミュニティのイベントを開始日時の昇順で返す。DRAFT は作成者（`viewer`）にだけ含める。
    fn paginate_for_community(
        &self,
        community_id: &CommunityId,
        viewer: Option<&AccountId>,
        page: Page,
    ) -> impl Future<Output = Result<Paginated<Event>, RepositoryError>> + Send;
}
