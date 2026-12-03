use sqlx::{FromRow, QueryBuilder, Sqlite, SqlitePool};

use super::db_error;
use crate::domain::account::AccountId;
use crate::domain::community::{
    Community, CommunityCategory, CommunityFilter, CommunityId, CommunityMember,
    CommunityRepository, CommunityVisibility, MemberRole, MemberStatus,
};
use crate::domain::shared::{Page, Paginated, RepositoryError};
use crate::support::time::{from_iso, to_iso};

#[derive(FromRow)]
struct CommunityRow {
    id: String,
    name: String,
    description: Option<String>,
    category: String,
    visibility: String,
    created_at: String,
    updated_at: String,
}

impl From<CommunityRow> for Community {
    fn from(r: CommunityRow) -> Self {
        Self {
            id: CommunityId::new(r.id),
            name: r.name,
            description: r.description,
            category: CommunityCategory::parse(&r.category).unwrap_or(CommunityCategory::Tech),
            // 不明な値は公開範囲を狭める側に倒す
            visibility: CommunityVisibility::parse(&r.visibility)
                .unwrap_or(CommunityVisibility::Private),
            created_at: from_iso(&r.created_at),
            updated_at: from_iso(&r.updated_at),
        }
    }
}

/// 絞り込み条件を WHERE 句として積む（値はすべてバインドする）
fn push_filter(qb: &mut QueryBuilder<'_, Sqlite>, filter: &CommunityFilter) {
    qb.push(" WHERE 1 = 1");
    if let Some(category) = filter.category {
        qb.push(" AND category = ").push_bind(category.as_str());
    }
    if let Some(visibility) = filter.visibility {
        qb.push(" AND visibility = ").push_bind(visibility.as_str());
    }
    if let Some(account_id) = &filter.member_account_id {
        qb.push(
            " AND EXISTS (SELECT 1 FROM community_members m \
             WHERE m.community_id = communities.id AND m.status = ",
        )
        .push_bind(MemberStatus::Active.as_str())
        .push(" AND m.account_id = ")
        .push_bind(account_id.as_str().to_string())
        .push(")");
    }
}

#[derive(Clone)]
pub struct SqliteCommunityRepository {
    pool: SqlitePool,
}

impl SqliteCommunityRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

impl CommunityRepository for SqliteCommunityRepository {
    async fn find_by_id(&self, id: &CommunityId) -> Result<Option<Community>, RepositoryError> {
        sqlx::query_as::<_, CommunityRow>("SELECT * FROM communities WHERE id = ?")
            .bind(id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map(|row| row.map(Community::from))
            .map_err(db_error("communities.find_by_id"))
    }

    async fn find_by_name(&self, name: &str) -> Result<Option<Community>, RepositoryError> {
        sqlx::query_as::<_, CommunityRow>("SELECT * FROM communities WHERE name = ?")
            .bind(name)
            .fetch_optional(&self.pool)
            .await
            .map(|row| row.map(Community::from))
            .map_err(db_error("communities.find_by_name"))
    }

    async fn save_with_owner(
        &self,
        community: &Community,
        owner: &CommunityMember,
    ) -> Result<(), RepositoryError> {
        let error = || db_error("communities.save_with_owner");
        let mut tx = self.pool.begin().await.map_err(error())?;
        sqlx::query(
            "INSERT INTO communities (id, name, description, category, visibility, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(community.id.as_str())
        .bind(&community.name)
        .bind(&community.description)
        .bind(community.category.as_str())
        .bind(community.visibility.as_str())
        .bind(to_iso(&community.created_at))
        .bind(to_iso(&community.updated_at))
        .execute(&mut *tx)
        .await
        .map_err(error())?;
        sqlx::query(
            "INSERT INTO community_members (id, community_id, account_id, role, status, created_at) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(owner.id.as_str())
        .bind(owner.community_id.as_str())
        .bind(owner.account_id.as_str())
        .bind(owner.role.as_str())
        .bind(owner.status.as_str())
        .bind(to_iso(&owner.created_at))
        .execute(&mut *tx)
        .await
        .map_err(error())?;
        tx.commit().await.map_err(error())
    }

    async fn paginate(
        &self,
        filter: &CommunityFilter,
        page: Page,
    ) -> Result<Paginated<Community>, RepositoryError> {
        let mut count = QueryBuilder::<Sqlite>::new("SELECT COUNT(*) FROM communities");
        push_filter(&mut count, filter);
        let total: i64 = count
            .build_query_scalar()
            .fetch_one(&self.pool)
            .await
            .map_err(db_error("communities.count"))?;

        let mut select = QueryBuilder::<Sqlite>::new("SELECT * FROM communities");
        push_filter(&mut select, filter);
        select
            .push(" ORDER BY created_at DESC LIMIT ")
            .push_bind(page.limit)
            .push(" OFFSET ")
            .push_bind(page.offset);
        let rows = select
            .build_query_as::<CommunityRow>()
            .fetch_all(&self.pool)
            .await
            .map_err(db_error("communities.paginate"))?;
        Ok(Paginated::new(
            rows.into_iter().map(Community::from).collect(),
            total,
        ))
    }

    async fn count_owned_by(&self, account_id: &AccountId) -> Result<i64, RepositoryError> {
        sqlx::query_scalar(
            "SELECT COUNT(*) FROM community_members WHERE account_id = ? AND role = ?",
        )
        .bind(account_id.as_str())
        .bind(MemberRole::Owner.as_str())
        .fetch_one(&self.pool)
        .await
        .map_err(db_error("communities.count_owned_by"))
    }
}
