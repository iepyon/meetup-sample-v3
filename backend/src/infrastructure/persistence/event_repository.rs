use sqlx::{FromRow, SqlitePool};

use super::db_error;
use crate::domain::account::AccountId;
use crate::domain::community::CommunityId;
use crate::domain::event::{Event, EventFormat, EventId, EventRepository, EventStatus};
use crate::domain::shared::{Page, Paginated, RepositoryError};
use crate::support::time::{from_iso, to_iso};

#[derive(FromRow)]
struct EventRow {
    id: String,
    community_id: String,
    created_by: String,
    title: String,
    description: Option<String>,
    starts_at: String,
    ends_at: String,
    format: String,
    capacity: i64,
    status: String,
    created_at: String,
    updated_at: String,
}

impl From<EventRow> for Event {
    fn from(r: EventRow) -> Self {
        Self {
            id: EventId::new(r.id),
            community_id: CommunityId::new(r.community_id),
            created_by: AccountId::new(r.created_by),
            title: r.title,
            description: r.description,
            starts_at: from_iso(&r.starts_at),
            ends_at: from_iso(&r.ends_at),
            format: EventFormat::parse(&r.format).unwrap_or(EventFormat::Online),
            capacity: r.capacity,
            status: EventStatus::parse(&r.status).unwrap_or(EventStatus::Draft),
            created_at: from_iso(&r.created_at),
            updated_at: from_iso(&r.updated_at),
        }
    }
}

#[derive(Clone)]
pub struct SqliteEventRepository {
    pool: SqlitePool,
}

impl SqliteEventRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

impl EventRepository for SqliteEventRepository {
    async fn save(&self, event: &Event) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO events (id, community_id, created_by, title, description, starts_at, \
             ends_at, format, capacity, status, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET title = excluded.title, description = excluded.description, \
             starts_at = excluded.starts_at, ends_at = excluded.ends_at, format = excluded.format, \
             capacity = excluded.capacity, status = excluded.status, updated_at = excluded.updated_at",
        )
        .bind(event.id.as_str())
        .bind(event.community_id.as_str())
        .bind(event.created_by.as_str())
        .bind(&event.title)
        .bind(&event.description)
        .bind(to_iso(&event.starts_at))
        .bind(to_iso(&event.ends_at))
        .bind(event.format.as_str())
        .bind(event.capacity)
        .bind(event.status.as_str())
        .bind(to_iso(&event.created_at))
        .bind(to_iso(&event.updated_at))
        .execute(&self.pool)
        .await
        .map(|_| ())
        .map_err(db_error("events.save"))
    }

    async fn paginate_for_community(
        &self,
        community_id: &CommunityId,
        viewer: Option<&AccountId>,
        page: Page,
    ) -> Result<Paginated<Event>, RepositoryError> {
        // DRAFT は作成者本人にだけ見える（閲覧者なしは空文字。created_by は UUID のため一致しない）
        let viewer = viewer.map_or("", AccountId::as_str);
        let draft = EventStatus::Draft.as_str();
        let rows = sqlx::query_as::<_, EventRow>(
            "SELECT * FROM events WHERE community_id = ? AND (status != ? OR created_by = ?) \
             ORDER BY starts_at ASC LIMIT ? OFFSET ?",
        )
        .bind(community_id.as_str())
        .bind(draft)
        .bind(viewer)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_error("events.paginate_for_community"))?;
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM events WHERE community_id = ? AND (status != ? OR created_by = ?)",
        )
        .bind(community_id.as_str())
        .bind(draft)
        .bind(viewer)
        .fetch_one(&self.pool)
        .await
        .map_err(db_error("events.count_for_community"))?;
        Ok(Paginated::new(
            rows.into_iter().map(Event::from).collect(),
            total,
        ))
    }
}
