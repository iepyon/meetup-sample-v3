use serde::Serialize;

use crate::domain::community::Community;
use crate::support::time::to_iso;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommunityResource {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub category: &'static str,
    pub visibility: &'static str,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Community> for CommunityResource {
    fn from(community: &Community) -> Self {
        Self {
            id: community.id.to_string(),
            name: community.name.clone(),
            description: community.description.clone(),
            category: community.category.as_str(),
            visibility: community.visibility.as_str(),
            created_at: to_iso(&community.created_at),
            updated_at: to_iso(&community.updated_at),
        }
    }
}
