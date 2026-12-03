//! API リソース（Laravel の `JsonResource` 相当）。ドメインモデルを応答 JSON の形に変換する。
//!
//! 応答の形（キー名は camelCase、日時は ISO 8601 ミリ秒・Z）はここで型として固定する。
//! パスワードハッシュなど外に出さない値は、そもそもフィールドを持たない。

mod account_resource;
mod community_resource;
mod event_resource;
mod member_resource;

pub use account_resource::AccountResource;
pub use community_resource::CommunityResource;
pub use event_resource::{EventResource, EventSummaryResource};
pub use member_resource::{MemberListingResource, MemberResource};
