use chrono::{DateTime, Utc};

use super::rules::{
    CAPACITY_MAX, DESCRIPTION_MAX_CHARS, NAME_MAX_CHARS, optional_nullable_string,
    required_datetime, required_enum, required_int, required_string,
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
        let title = required_string(&body, "title", 1, NAME_MAX_CHARS)?;
        let description = optional_nullable_string(&body, "description", DESCRIPTION_MAX_CHARS)?;
        let starts_at = required_datetime(&body, "startsAt")?;
        let ends_at = required_datetime(&body, "endsAt")?;
        let format = required_enum(&body, "format", EventFormat::ALL, EventFormat::parse)?;
        let capacity = required_int(&body, "capacity", 1, CAPACITY_MAX)?;
        Ok(Self {
            community_id,
            title,
            description,
            starts_at,
            ends_at,
            format,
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
