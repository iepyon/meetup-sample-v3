use sqlx::{Executor, FromRow, Sqlite, SqlitePool};

use super::db_error;
use crate::domain::account::AccountId;
use crate::domain::community::{
    CommunityId, CommunityMember, CommunityMemberRepository, MemberId, MemberListing, MemberRole,
    MemberStatus,
};
use crate::domain::shared::{Page, Paginated, RepositoryError};
use crate::support::time::{from_iso, to_iso};

#[derive(FromRow)]
struct MemberRow {
    id: String,
    community_id: String,
    account_id: String,
    role: String,
    status: String,
    created_at: String,
}

impl From<MemberRow> for CommunityMember {
    fn from(r: MemberRow) -> Self {
        Self {
            id: MemberId::new(r.id),
            community_id: CommunityId::new(r.community_id),
            account_id: AccountId::new(r.account_id),
            // 不明な値は権限を持たない側に倒す
            role: MemberRole::parse(&r.role).unwrap_or(MemberRole::Member),
            status: MemberStatus::parse(&r.status).unwrap_or(MemberStatus::Pending),
            created_at: from_iso(&r.created_at),
        }
    }
}

/// メンバー行 + アカウント名（列の変換は `MemberRow` に任せる）
#[derive(FromRow)]
struct MemberListingRow {
    #[sqlx(flatten)]
    member: MemberRow,
    account_name: String,
}

impl From<MemberListingRow> for MemberListing {
    fn from(r: MemberListingRow) -> Self {
        let member = CommunityMember::from(r.member);
        Self {
            id: member.id,
            community_id: member.community_id,
            account_id: member.account_id,
            account_name: r.account_name,
            role: member.role,
            status: member.status,
            created_at: member.created_at,
        }
    }
}

/// メンバーの保存（新規は INSERT、既存はロールと状態だけ更新）。
/// コミュニティ作成時のトランザクション内（オーナー登録）からも使う。
pub(super) async fn upsert_member<'e, E>(
    executor: E,
    member: &CommunityMember,
) -> Result<(), sqlx::Error>
where
    E: Executor<'e, Database = Sqlite>,
{
    sqlx::query(
        "INSERT INTO community_members (id, community_id, account_id, role, status, created_at) \
         VALUES (?, ?, ?, ?, ?, ?) \
         ON CONFLICT(id) DO UPDATE SET role = excluded.role, status = excluded.status",
    )
    .bind(member.id.as_str())
    .bind(member.community_id.as_str())
    .bind(member.account_id.as_str())
    .bind(member.role.as_str())
    .bind(member.status.as_str())
    .bind(to_iso(&member.created_at))
    .execute(executor)
    .await
    .map(|_| ())
}

#[derive(Clone)]
pub struct SqliteCommunityMemberRepository {
    pool: SqlitePool,
}

impl SqliteCommunityMemberRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

impl CommunityMemberRepository for SqliteCommunityMemberRepository {
    async fn find_by_id(&self, id: &MemberId) -> Result<Option<CommunityMember>, RepositoryError> {
        sqlx::query_as::<_, MemberRow>("SELECT * FROM community_members WHERE id = ?")
            .bind(id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map(|row| row.map(CommunityMember::from))
            .map_err(db_error("community_members.find_by_id"))
    }

    async fn find_membership(
        &self,
        community_id: &CommunityId,
        account_id: &AccountId,
    ) -> Result<Option<CommunityMember>, RepositoryError> {
        sqlx::query_as::<_, MemberRow>(
            "SELECT * FROM community_members WHERE community_id = ? AND account_id = ?",
        )
        .bind(community_id.as_str())
        .bind(account_id.as_str())
        .fetch_optional(&self.pool)
        .await
        .map(|row| row.map(CommunityMember::from))
        .map_err(db_error("community_members.find_membership"))
    }

    async fn save(&self, member: &CommunityMember) -> Result<(), RepositoryError> {
        upsert_member(&self.pool, member)
            .await
            .map_err(db_error("community_members.save"))
    }

    async fn delete(&self, id: &MemberId) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM community_members WHERE id = ?")
            .bind(id.as_str())
            .execute(&self.pool)
            .await
            .map(|_| ())
            .map_err(db_error("community_members.delete"))
    }

    async fn paginate_listings(
        &self,
        community_id: &CommunityId,
        include_pending: bool,
        page: Page,
    ) -> Result<Paginated<MemberListing>, RepositoryError> {
        let active = MemberStatus::Active.as_str();
        // PENDING を含めないときは ACTIVE を 2 回渡し、条件を ACTIVE のみに保つ
        let second = if include_pending {
            MemberStatus::Pending.as_str()
        } else {
            active
        };
        let rows = sqlx::query_as::<_, MemberListingRow>(
            "SELECT m.id, m.community_id, m.account_id, a.name AS account_name, \
                    m.role, m.status, m.created_at \
             FROM community_members m JOIN accounts a ON a.id = m.account_id \
             WHERE m.community_id = ? AND m.status IN (?, ?) \
             ORDER BY (m.status = ?) ASC, m.created_at ASC LIMIT ? OFFSET ?",
        )
        .bind(community_id.as_str())
        .bind(active)
        .bind(second)
        .bind(active)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_error("community_members.paginate_listings"))?;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM community_members WHERE community_id = ? AND status IN (?, ?)",
        )
        .bind(community_id.as_str())
        .bind(active)
        .bind(second)
        .fetch_one(&self.pool)
        .await
        .map_err(db_error("community_members.count_listings"))?;
        Ok(Paginated::new(
            rows.into_iter().map(MemberListing::from).collect(),
            total,
        ))
    }
}
