use super::rules::{optional_nullable_string, required_enum, required_string};
use super::{FormRequest, RequestInput, form_request};
use crate::app::exceptions::{ApiError, ApiResult};
use crate::domain::community::{CommunityCategory, CommunityId, CommunityVisibility, MemberId};
use crate::domain::shared::Page;

/// POST /communities
pub struct StoreCommunityRequest {
    pub name: String,
    pub description: Option<String>,
    pub category: CommunityCategory,
    pub visibility: CommunityVisibility,
}

impl FormRequest for StoreCommunityRequest {
    const HAS_BODY: bool = true;

    fn validate(input: &RequestInput) -> ApiResult<Self> {
        let body = input.json()?;
        let name = required_string(&body, "name", 1, 100)?;
        let description = optional_nullable_string(&body, "description", 1000)?;
        let category = required_enum(&body, "category", CommunityCategory::ALL)?;
        let visibility = required_enum(&body, "visibility", CommunityVisibility::ALL)?;
        Ok(Self {
            name,
            description,
            // required_enum は ALL の値しか返さないため parse は必ず成功する
            category: CommunityCategory::parse(category).unwrap_or(CommunityCategory::Tech),
            visibility: CommunityVisibility::parse(visibility)
                .unwrap_or(CommunityVisibility::Public),
        })
    }
}

/// GET /communities?category=&member=me&limit=&offset=
pub struct IndexCommunityRequest {
    pub page: Page,
    pub category: Option<CommunityCategory>,
    /// `member=me`: 自分が所属するコミュニティに限る（認証が必要）
    pub member_me: bool,
}

impl FormRequest for IndexCommunityRequest {
    fn validate(input: &RequestInput) -> ApiResult<Self> {
        let page = input.page()?;
        let query = input.query()?;
        let category = match query.get("category") {
            None => None,
            Some(value) => Some(CommunityCategory::parse(value).ok_or_else(|| {
                ApiError::validation(format!(
                    "request/query/category must be equal to one of the allowed values: {}",
                    CommunityCategory::ALL.join(", ")
                ))
            })?),
        };
        let member_me = match query.get("member").map(String::as_str) {
            None => false,
            Some("me") => true,
            Some(_) => {
                return Err(ApiError::validation(
                    "request/query/member must be equal to one of the allowed values: me",
                ));
            }
        };
        Ok(Self {
            page,
            category,
            member_me,
        })
    }
}

/// `/communities/{id}` 配下の操作（詳細・参加・自分の脱退）
pub struct CommunityRequest {
    pub community_id: CommunityId,
}

impl FormRequest for CommunityRequest {
    fn validate(input: &RequestInput) -> ApiResult<Self> {
        Ok(Self {
            community_id: CommunityId::new(input.uuid_param("id")?),
        })
    }
}

/// `/communities/{id}/members/{memberId}` 配下の操作（脱退・承認・拒否）
pub struct MemberRequest {
    pub community_id: CommunityId,
    pub member_id: MemberId,
}

impl FormRequest for MemberRequest {
    fn validate(input: &RequestInput) -> ApiResult<Self> {
        Ok(Self {
            community_id: CommunityId::new(input.uuid_param("id")?),
            member_id: MemberId::new(input.uuid_param("memberId")?),
        })
    }
}

/// GET /communities/{id}/members?limit=&offset=
pub struct IndexMemberRequest {
    pub community_id: CommunityId,
    pub page: Page,
}

impl FormRequest for IndexMemberRequest {
    fn validate(input: &RequestInput) -> ApiResult<Self> {
        Ok(Self {
            community_id: CommunityId::new(input.uuid_param("id")?),
            page: input.page()?,
        })
    }
}

form_request!(
    StoreCommunityRequest,
    IndexCommunityRequest,
    CommunityRequest,
    MemberRequest,
    IndexMemberRequest,
);
