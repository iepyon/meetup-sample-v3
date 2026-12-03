//! FormRequest（Laravel の `FormRequest` 相当）。
//!
//! 1 ルート = 1 リクエスト型で、パス・クエリ・ボディの検証を `validate` に宣言的に書く。
//! controller は最初に `validated::<XxxRequest>(&mut req)` を呼ぶ。検証に失敗すると
//! 400 になる（認証の 401 はその後で判定するため、検証が先に行われる）。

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

use ferro::Request;

use crate::app::exceptions::ApiResult;

pub trait FormRequest: Sized {
    /// ボディ（JSON）を読むか。読まない型はボディの上限検査やパースを行わない
    const HAS_BODY: bool = false;

    fn validate(input: &RequestInput) -> ApiResult<Self>;
}

/// FormRequest で検証する（Laravel のコントローラー引数の型注入に相当）。
/// controller の最初に呼ぶ。検証に失敗すると 400 で、認証（401）より先に返る。
pub async fn validated<T: FormRequest>(req: &mut Request) -> ApiResult<T> {
    let input = RequestInput::extract(req, T::HAS_BODY).await?;
    T::validate(&input)
}
