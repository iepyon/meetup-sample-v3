use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde_json::{Value, json};

use super::new_id;
use crate::app::exceptions::ApiResult;
use crate::app::http::middleware::Auth;
use crate::app::http::requests::{IndexEventRequest, StoreEventRequest};
use crate::app::http::resources::{EventResource, EventSummaryResource};
use crate::app::policies::CommunityPolicy;
use crate::app::providers::AppState;
use crate::application::event::{CreateEvent, ListEvents};
use crate::domain::event::{EventId, NewEvent};

/// GET /communities/{id}/events - イベント一覧（DRAFT は作成者のみ）
pub async fn index(
    State(state): State<AppState>,
    auth: Auth,
    request: IndexEventRequest,
) -> ApiResult<Json<Value>> {
    let page = ListEvents {
        communities: &state.communities(),
        members: &state.members(),
        events: &state.events(),
    }
    .execute(&request.community_id, auth.id(), request.page)
    .await?;
    let events: Vec<EventSummaryResource> =
        page.items.iter().map(EventSummaryResource::from).collect();
    Ok(Json(json!({ "events": events, "total": page.total })))
}

/// POST /communities/{id}/events - イベント作成（ACTIVE な OWNER / ADMIN のみ）
pub async fn store(
    State(state): State<AppState>,
    auth: Auth,
    request: StoreEventRequest,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let account_id = auth.authenticated()?;
    CommunityPolicy {
        members: &state.members(),
    }
    .authorize_manage(&request.community_id, &account_id)
    .await?;

    let event = CreateEvent {
        communities: &state.communities(),
        events: &state.events(),
        dispatcher: state.event_events(),
    }
    .execute(NewEvent {
        id: EventId::new(new_id()),
        community_id: request.community_id,
        created_by: account_id,
        title: request.title,
        description: request.description,
        starts_at: request.starts_at,
        ends_at: request.ends_at,
        format: request.format,
        capacity: request.capacity,
        now: chrono::Utc::now(),
    })
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "event": EventResource::from(&event) })),
    ))
}
