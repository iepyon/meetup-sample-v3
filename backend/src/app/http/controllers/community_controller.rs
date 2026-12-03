use ferro::{HttpResponse, Request};
use http::StatusCode;
use serde_json::json;

use super::{new_id, respond};
use crate::app::exceptions::ApiResult;
use crate::app::http::middleware::Auth;
use crate::app::http::requests::{
    CommunityRequest, IndexCommunityRequest, StoreCommunityRequest, validated,
};
use crate::app::http::resources::CommunityResource;
use crate::app::providers::AppState;
use crate::application::community::{
    CreateCommunity, CreateCommunityCommand, GetCommunity, ListCommunities, ListCommunitiesQuery,
};
use crate::domain::community::{CommunityId, MemberId};

/// GET /communities - 一覧（未ログインは PUBLIC のみ。`member=me` は所属コミュニティ・要認証）
pub async fn index(state: AppState, mut req: Request) -> ApiResult<HttpResponse> {
    let request: IndexCommunityRequest = validated(&mut req).await?;
    let auth = Auth::from_request(&state, &req);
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
    respond(
        StatusCode::OK,
        json!({ "communities": communities, "total": page.total }),
    )
}

/// POST /communities - 作成（作成者が OWNER になる）
pub async fn store(state: AppState, mut req: Request) -> ApiResult<HttpResponse> {
    let request: StoreCommunityRequest = validated(&mut req).await?;
    let auth = Auth::from_request(&state, &req);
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
    respond(
        StatusCode::CREATED,
        json!({ "community": CommunityResource::from(&community) }),
    )
}

/// GET /communities/{id} - 詳細（PRIVATE は ACTIVE メンバーのみ。それ以外は 404）
pub async fn show(state: AppState, mut req: Request) -> ApiResult<HttpResponse> {
    let request: CommunityRequest = validated(&mut req).await?;
    let auth = Auth::from_request(&state, &req);
    let community = GetCommunity {
        communities: &state.communities(),
        members: &state.members(),
    }
    .execute(&request.community_id, auth.id())
    .await?;
    respond(
        StatusCode::OK,
        json!({ "community": CommunityResource::from(&community) }),
    )
}
