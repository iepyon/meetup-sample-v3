//! Community コンテキスト（コミュニティとメンバーシップ）

mod errors;
mod events;
mod member;
mod model;
mod repository;

pub use errors::MembershipError;
pub use events::{CommunityDomainEvent, MembershipChanged};
pub use member::{CommunityMember, MANAGER_ROLES, MemberId, MemberRole, MemberStatus};
pub use model::{Community, CommunityCategory, CommunityId, CommunityVisibility, NewCommunity};
pub use repository::{
    CommunityFilter, CommunityMemberRepository, CommunityRepository, MemberListing,
};
