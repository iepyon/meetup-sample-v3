use ferro::{HttpResponse, Request};
use http::StatusCode;

use super::respond;
use crate::app::exceptions::ApiResult;
use crate::app::http::middleware::Auth;
use crate::app::http::requests::{MemberRequest, validated};
use crate::app::http::resources::MemberResource;
use crate::app::policies::CommunityPolicy;
use crate::app::providers::AppState;
use crate::application::community::{ApproveMember, RejectMember, ReviewMemberCommand};

/// 認証 → 認可（ACTIVE な OWNER / ADMIN のみ）を通し、審査の入力を作る
async fn authorize_review(
    state: &AppState,
    auth: &Auth,
    request: MemberRequest,
) -> ApiResult<ReviewMemberCommand> {
    let account_id = auth.authenticated()?;
    CommunityPolicy {
        members: &state.members(),
    }
    .authorize_manage(&request.community_id, &account_id)
    .await?;
    Ok(ReviewMemberCommand {
        community_id: request.community_id,
        member_id: request.member_id,
        now: chrono::Utc::now(),
    })
}

/// PATCH /communities/{id}/members/{memberId}/approve - 参加申請の承認
pub async fn approve(state: AppState, mut req: Request) -> ApiResult<HttpResponse> {
    let request: MemberRequest = validated(&mut req).await?;
    let auth = Auth::from_request(&state, &req);
    let command = authorize_review(&state, &auth, request).await?;
    let member = ApproveMember {
        communities: &state.communities(),
        members: &state.members(),
        events: state.community_events(),
    }
    .execute(command)
    .await?;
    respond(StatusCode::OK, MemberResource::from(&member))
}

/// PATCH /communities/{id}/members/{memberId}/reject - 参加申請の拒否
pub async fn reject(state: AppState, mut req: Request) -> ApiResult<HttpResponse> {
    let request: MemberRequest = validated(&mut req).await?;
    let auth = Auth::from_request(&state, &req);
    let command = authorize_review(&state, &auth, request).await?;
    RejectMember {
        communities: &state.communities(),
        members: &state.members(),
        events: state.community_events(),
    }
    .execute(command)
    .await?;
    Ok(HttpResponse::new().status(StatusCode::NO_CONTENT.as_u16()))
}
