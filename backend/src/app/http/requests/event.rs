use chrono::{DateTime, Utc};

use super::rules::{
    optional_nullable_string, required_datetime, required_enum, required_int, required_string,
};
use super::{FormRequest, RequestInput, form_request};
use crate::app::exceptions::ApiResult;
use crate::domain::community::CommunityId;
use crate::domain::event::EventFormat;
use crate::domain::shared::Page;

/// POST /communities/{id}/events
pub struct StoreEventRequest {
    pub community_id: CommunityId,
    pub title: String,
    pub description: Option<String>,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub format: EventFormat,
    pub capacity: i64,
}

impl FormRequest for StoreEventRequest {
    const HAS_BODY: bool = true;

    fn validate(input: &RequestInput) -> ApiResult<Self> {
        let community_id = CommunityId::new(input.uuid_param("id")?);
        let body = input.json()?;
        let title = required_string(&body, "title", 1, 100)?;
        let description = optional_nullable_string(&body, "description", 1000)?;
        let starts_at = required_datetime(&body, "startsAt")?;
        let ends_at = required_datetime(&body, "endsAt")?;
        let format = required_enum(&body, "format", EventFormat::ALL)?;
        let capacity = required_int(&body, "capacity", 1, 1000)?;
        Ok(Self {
            community_id,
            title,
            description,
            starts_at,
            ends_at,
            // required_enum は ALL の値しか返さないため parse は必ず成功する
            format: EventFormat::parse(format).unwrap_or(EventFormat::Online),
            capacity,
        })
    }
}

/// GET /communities/{id}/events?limit=&offset=
pub struct IndexEventRequest {
    pub community_id: CommunityId,
    pub page: Page,
}

impl FormRequest for IndexEventRequest {
    fn validate(input: &RequestInput) -> ApiResult<Self> {
        Ok(Self {
            community_id: CommunityId::new(input.uuid_param("id")?),
            page: input.page()?,
        })
    }
}

form_request!(StoreEventRequest, IndexEventRequest);
