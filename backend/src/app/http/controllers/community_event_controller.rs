use ferro::{HttpResponse, Request};
use http::StatusCode;
use serde_json::json;

use super::{new_id, respond};
use crate::app::exceptions::ApiResult;
use crate::app::http::middleware::Auth;
use crate::app::http::requests::{IndexEventRequest, StoreEventRequest, validated};
use crate::app::http::resources::{EventResource, EventSummaryResource};
use crate::app::policies::CommunityPolicy;
use crate::app::providers::AppState;
use crate::application::event::{CreateEvent, ListEvents};
use crate::domain::event::{EventId, NewEvent};

/// GET /communities/{id}/events - イベント一覧（DRAFT は作成者のみ）
pub async fn index(state: AppState, mut req: Request) -> ApiResult<HttpResponse> {
    let request: IndexEventRequest = validated(&mut req).await?;
    let auth = Auth::from_request(&state, &req);
    let page = ListEvents {
        communities: &state.communities(),
        members: &state.members(),
        events: &state.events(),
    }
    .execute(&request.community_id, auth.id(), request.page)
    .await?;
    let events: Vec<EventSummaryResource> =
        page.items.iter().map(EventSummaryResource::from).collect();
    respond(
        StatusCode::OK,
        json!({ "events": events, "total": page.total }),
    )
}

/// POST /communities/{id}/events - イベント作成（ACTIVE な OWNER / ADMIN のみ）
pub async fn store(state: AppState, mut req: Request) -> ApiResult<HttpResponse> {
    let request: StoreEventRequest = validated(&mut req).await?;
    let auth = Auth::from_request(&state, &req);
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
    respond(
        StatusCode::CREATED,
        json!({ "event": EventResource::from(&event) }),
    )
}
