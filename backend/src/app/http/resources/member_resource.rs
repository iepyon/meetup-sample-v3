use serde::Serialize;

use crate::application::community::MemberListItem;
use crate::domain::community::CommunityMember;
use crate::support::time::to_iso;

/// 参加・承認の結果として返すメンバー
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberResource {
    pub id: String,
    pub community_id: String,
    pub account_id: String,
    pub role: &'static str,
    pub status: &'static str,
    pub created_at: String,
}

impl From<&CommunityMember> for MemberResource {
    fn from(member: &CommunityMember) -> Self {
        Self {
            id: member.id.to_string(),
            community_id: member.community_id.to_string(),
            account_id: member.account_id.to_string(),
            role: member.role.as_str(),
            status: member.status.as_str(),
            created_at: to_iso(&member.created_at),
        }
    }
}

/// メンバー一覧の 1 行。`accountId` は閲覧者が ACTIVE メンバーのときだけ含める
/// （Laravel の `$this->when()` 相当）。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberListingResource {
    pub id: String,
    pub community_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    pub account_name: String,
    pub role: &'static str,
    pub status: &'static str,
    pub created_at: String,
}

impl From<&MemberListItem> for MemberListingResource {
    fn from(item: &MemberListItem) -> Self {
        let listing = &item.listing;
        Self {
            id: listing.id.to_string(),
            community_id: listing.community_id.to_string(),
            account_id: item
                .expose_account_id
                .then(|| listing.account_id.to_string()),
            account_name: listing.account_name.clone(),
            role: listing.role.as_str(),
            status: listing.status.as_str(),
            created_at: to_iso(&listing.created_at),
        }
    }
}
