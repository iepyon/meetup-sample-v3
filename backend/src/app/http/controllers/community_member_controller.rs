use ferro::{HttpResponse, Request};
use http::StatusCode;
use serde_json::json;

use super::{new_id, respond};
use crate::app::exceptions::ApiResult;
use crate::app::http::middleware::Auth;
use crate::app::http::requests::{CommunityRequest, IndexMemberRequest, MemberRequest, validated};
use crate::app::http::resources::{MemberListingResource, MemberResource};
use crate::app::providers::AppState;
use crate::application::community::{
    JoinCommunity, JoinCommunityCommand, LeaveCommunity, LeaveCommunityCommand, ListMembers,
};
use crate::domain::community::{CommunityId, MemberId};

/// GET /communities/{id}/members - メンバー一覧（承認待ちは審査できる閲覧者にだけ含める）
pub async fn index(state: AppState, mut req: Request) -> ApiResult<HttpResponse> {
    let request: IndexMemberRequest = validated(&mut req).await?;
    let auth = Auth::from_request(&state, &req);
    let page = ListMembers {
        communities: &state.communities(),
        members: &state.members(),
    }
    .execute(&request.community_id, auth.id(), request.page)
    .await?;
    let members: Vec<MemberListingResource> =
        page.items.iter().map(MemberListingResource::from).collect();
    respond(
        StatusCode::OK,
        json!({ "members": members, "total": page.total }),
    )
}

/// POST /communities/{id}/members - 参加（PUBLIC は ACTIVE、PRIVATE は承認待ち）
pub async fn store(state: AppState, mut req: Request) -> ApiResult<HttpResponse> {
    let request: CommunityRequest = validated(&mut req).await?;
    let auth = Auth::from_request(&state, &req);
    let account_id = auth.authenticated()?;
    let member = JoinCommunity {
        communities: &state.communities(),
        members: &state.members(),
        events: state.community_events(),
    }
    .execute(JoinCommunityCommand {
        community_id: request.community_id,
        account_id,
        member_id: MemberId::new(new_id()),
        now: chrono::Utc::now(),
    })
    .await?;
    respond(StatusCode::CREATED, MemberResource::from(&member))
}

/// DELETE /communities/{id}/members/me - 自分の脱退
pub async fn destroy_me(state: AppState, mut req: Request) -> ApiResult<HttpResponse> {
    let request: CommunityRequest = validated(&mut req).await?;
    let auth = Auth::from_request(&state, &req);
    leave(&state, &auth, request.community_id, None).await
}

/// DELETE /communities/{id}/members/{memberId} - メンバー ID 指定の脱退（本人のみ）
pub async fn destroy(state: AppState, mut req: Request) -> ApiResult<HttpResponse> {
    let request: MemberRequest = validated(&mut req).await?;
    let auth = Auth::from_request(&state, &req);
    leave(&state, &auth, request.community_id, Some(request.member_id)).await
}

async fn leave(
    state: &AppState,
    auth: &Auth,
    community_id: CommunityId,
    member_id: Option<MemberId>,
) -> ApiResult<HttpResponse> {
    let account_id = auth.authenticated()?;
    LeaveCommunity {
        communities: &state.communities(),
        members: &state.members(),
        events: state.community_events(),
    }
    .execute(LeaveCommunityCommand {
        community_id,
        account_id,
        member_id,
        now: chrono::Utc::now(),
    })
    .await?;
    respond(StatusCode::OK, json!({}))
}
