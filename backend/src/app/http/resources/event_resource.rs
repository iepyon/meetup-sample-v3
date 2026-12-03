use serde::Serialize;

use crate::domain::event::Event;
use crate::support::time::to_iso;

/// イベントの詳細（作成結果）
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventResource {
    pub id: String,
    pub community_id: String,
    pub title: String,
    pub description: Option<String>,
    pub starts_at: String,
    pub ends_at: String,
    pub format: &'static str,
    pub capacity: i64,
    pub status: &'static str,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Event> for EventResource {
    fn from(event: &Event) -> Self {
        Self {
            id: event.id.to_string(),
            community_id: event.community_id.to_string(),
            title: event.title.clone(),
            description: event.description.clone(),
            starts_at: to_iso(&event.starts_at),
            ends_at: to_iso(&event.ends_at),
            format: event.format.as_str(),
            capacity: event.capacity,
            status: event.status.as_str(),
            created_at: to_iso(&event.created_at),
            updated_at: to_iso(&event.updated_at),
        }
    }
}

/// 一覧用の要約（説明・作成日時を含めない）
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventSummaryResource {
    pub id: String,
    pub community_id: String,
    pub title: String,
    pub status: &'static str,
    pub starts_at: String,
    pub ends_at: String,
    pub format: &'static str,
    pub capacity: i64,
}

impl From<&Event> for EventSummaryResource {
    fn from(event: &Event) -> Self {
        Self {
            id: event.id.to_string(),
            community_id: event.community_id.to_string(),
            title: event.title.clone(),
            status: event.status.as_str(),
            starts_at: to_iso(&event.starts_at),
            ends_at: to_iso(&event.ends_at),
            format: event.format.as_str(),
            capacity: event.capacity,
        }
    }
}
