use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde_json::{Value, json};

use super::new_id;
use crate::app::exceptions::ApiResult;
use crate::app::http::middleware::Auth;
use crate::app::http::requests::{CommunityRequest, IndexCommunityRequest, StoreCommunityRequest};
use crate::app::http::resources::CommunityResource;
use crate::app::providers::AppState;
use crate::application::community::{
    CreateCommunity, CreateCommunityCommand, GetCommunity, ListCommunities, ListCommunitiesQuery,
};
use crate::domain::community::{CommunityId, MemberId};

/// GET /communities - 一覧（未ログインは PUBLIC のみ。`member=me` は所属コミュニティ・要認証）
pub async fn index(
    State(state): State<AppState>,
    auth: Auth,
    request: IndexCommunityRequest,
) -> ApiResult<Json<Value>> {
    let member_of = if request.member_me {
        Some(auth.authenticated()?)
    } else {
        None
    };
    let page = ListCommunities {
        communities: &state.communities(),
    }
    .execute(ListCommunitiesQuery {
        category: request.category,
        member_of,
        page: request.page,
    })
    .await?;
    let communities: Vec<CommunityResource> =
        page.items.iter().map(CommunityResource::from).collect();
    Ok(Json(
        json!({ "communities": communities, "total": page.total }),
    ))
}

/// POST /communities - 作成（作成者が OWNER になる）
pub async fn store(
    State(state): State<AppState>,
    auth: Auth,
    request: StoreCommunityRequest,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let account_id = auth.authenticated()?;
    let (community, _owner) = CreateCommunity {
        communities: &state.communities(),
        events: state.community_events(),
    }
    .execute(CreateCommunityCommand {
        id: CommunityId::new(new_id()),
        owner_member_id: MemberId::new(new_id()),
        account_id,
        name: request.name,
        description: request.description,
        category: request.category,
        visibility: request.visibility,
        now: chrono::Utc::now(),
    })
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "community": CommunityResource::from(&community) })),
    ))
}

/// GET /communities/{id} - 詳細（PRIVATE は ACTIVE メンバーのみ。それ以外は 404）
pub async fn show(
    State(state): State<AppState>,
    auth: Auth,
    request: CommunityRequest,
) -> ApiResult<Json<Value>> {
    let community = GetCommunity {
        communities: &state.communities(),
        members: &state.members(),
    }
    .execute(&request.community_id, auth.id())
    .await?;
    Ok(Json(
        json!({ "community": CommunityResource::from(&community) }),
    ))
}
