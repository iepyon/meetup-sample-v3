use super::rules::{
    DESCRIPTION_MAX_CHARS, NAME_MAX_CHARS, optional_nullable_string, optional_query_enum,
    page_params, required_enum, required_string,
};
use super::{FormRequest, RequestInput, form_request};
use crate::app::exceptions::ApiResult;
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
        let name = required_string(&body, "name", 1, NAME_MAX_CHARS)?;
        let description = optional_nullable_string(&body, "description", DESCRIPTION_MAX_CHARS)?;
        let category = required_enum(
            &body,
            "category",
            CommunityCategory::ALL,
            CommunityCategory::parse,
        )?;
        let visibility = required_enum(
            &body,
            "visibility",
            CommunityVisibility::ALL,
            CommunityVisibility::parse,
        )?;
        Ok(Self {
            name,
            description,
            category,
            visibility,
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
        // クエリは 1 回だけデコードしてページングと絞り込みで共有する
        let query = input.query()?;
        let page = page_params(&query)?;
        let category = optional_query_enum(
            &query,
            "category",
            CommunityCategory::ALL,
            CommunityCategory::parse,
        )?;
        let member_me =
            optional_query_enum(&query, "member", &["me"], |v| (v == "me").then_some(()))?
                .is_some();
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
