use chrono::{DateTime, Utc};

use super::errors::EventScheduleError;
use crate::domain::account::AccountId;
use crate::domain::community::CommunityId;

crate::entity_id!(
    /// イベント ID
    EventId
);

crate::string_enum!(
    /// 開催形式
    EventFormat { Online => "ONLINE", Offline => "OFFLINE", Hybrid => "HYBRID" }
);
crate::string_enum!(
    /// ライフサイクル。作成直後は DRAFT（作成者にだけ見える）
    EventStatus { Draft => "DRAFT", Published => "PUBLISHED", Closed => "CLOSED", Cancelled => "CANCELLED" }
);

/// イベント集約
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub id: EventId,
    pub community_id: CommunityId,
    pub created_by: AccountId,
    pub title: String,
    pub description: Option<String>,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub format: EventFormat,
    pub capacity: i64,
    pub status: EventStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// イベント作成の入力。ID と時刻は呼び出し側（controller）が与える。
pub struct NewEvent {
    pub id: EventId,
    pub community_id: CommunityId,
    pub created_by: AccountId,
    pub title: String,
    pub description: Option<String>,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub format: EventFormat,
    pub capacity: i64,
    pub now: DateTime<Utc>,
}

impl Event {
    /// イベントを DRAFT で生成する（ファクトリ）。開始は未来、終了は開始より後でなければならない。
    pub fn schedule(input: NewEvent) -> Result<Self, EventScheduleError> {
        if input.starts_at <= input.now {
            return Err(EventScheduleError::StartsInPast);
        }
        if input.ends_at <= input.starts_at {
            return Err(EventScheduleError::EndsBeforeStart);
        }
        Ok(Self {
            id: input.id,
            community_id: input.community_id,
            created_by: input.created_by,
            title: input.title,
            description: input.description,
            starts_at: input.starts_at,
            ends_at: input.ends_at,
            format: input.format,
            capacity: input.capacity,
            status: EventStatus::Draft,
            created_at: input.now,
            updated_at: input.now,
        })
    }
}
