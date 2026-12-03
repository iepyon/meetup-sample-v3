use chrono::{DateTime, Utc};

use super::EventId;
use crate::domain::account::AccountId;
use crate::domain::community::CommunityId;

/// イベントが作成された
#[derive(Debug, Clone, PartialEq)]
pub struct EventCreated {
    pub event_id: EventId,
    pub community_id: CommunityId,
    pub created_by: AccountId,
    pub title: String,
    pub occurred_at: DateTime<Utc>,
}
