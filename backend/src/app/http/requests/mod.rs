//! FormRequest（Laravel の `FormRequest` 相当）。
//!
//! 1 ルート = 1 リクエスト型で、パス・クエリ・ボディの検証を `validate` に宣言的に書く。
//! 型は axum の extractor として controller の**最後の引数**に置く。検証に失敗すると
//! controller は呼ばれず 400 になる（認証の 401 は controller 内で判定するため、検証が先に行われる）。

mod auth;
mod community;
mod event;
mod input;
pub mod rules;

pub use auth::{LoginRequest, RegisterRequest};
pub use community::{
    CommunityRequest, IndexCommunityRequest, IndexMemberRequest, MemberRequest,
    StoreCommunityRequest,
};
pub use event::{IndexEventRequest, StoreEventRequest};
pub use input::RequestInput;

use crate::app::exceptions::ApiResult;

pub trait FormRequest: Sized {
    /// ボディ（JSON）を読むか。読まない型はボディの上限検査やパースを行わない
    const HAS_BODY: bool = false;

    fn validate(input: &RequestInput) -> ApiResult<Self>;
}

/// `FormRequest` を axum の `FromRequest` として使えるようにする（orphan rule のため型ごとに実装する）。
macro_rules! form_request {
    ($($request:ty),+ $(,)?) => {$(
        impl<S: Send + Sync> axum::extract::FromRequest<S> for $request {
            type Rejection = axum::response::Response;

            async fn from_request(
                req: axum::extract::Request,
                state: &S,
            ) -> Result<Self, Self::Rejection> {
                let input = $crate::app::http::requests::RequestInput::extract(
                    req,
                    state,
                    <Self as $crate::app::http::requests::FormRequest>::HAS_BODY,
                )
                .await?;
                <Self as $crate::app::http::requests::FormRequest>::validate(&input)
                    .map_err(axum::response::IntoResponse::into_response)
            }
        }
    )+};
}

pub(crate) use form_request;
