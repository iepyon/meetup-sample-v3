use std::sync::Arc;

use sqlx::SqlitePool;

use crate::domain::community::CommunityDomainEvent;
use crate::domain::event::EventCreated;
use crate::domain::shared::EventDispatcher;
use crate::infrastructure::persistence::{
    SqliteAccountRepository, SqliteCommunityMemberRepository, SqliteCommunityRepository,
    SqliteEventRepository,
};
use crate::infrastructure::security::{BcryptHasher, JwtGuard};

/// サービスコンテナ（Laravel の `AppServiceProvider` のバインディング相当）。
///
/// ドメインのポート（リポジトリ・ハッシャー）に具体的なアダプタを結び付ける唯一の場所。
/// `routes::action` がハンドラごとに閉じ込めて controller に渡し、controller はここから依存を取り出して Action に渡す。
#[derive(Clone)]
pub struct AppState {
    pool: SqlitePool,
    guard: JwtGuard,
    hasher: BcryptHasher,
    community_events: Arc<EventDispatcher<CommunityDomainEvent>>,
    event_events: Arc<EventDispatcher<EventCreated>>,
}

impl AppState {
    pub fn new(pool: SqlitePool, jwt_secret: impl AsRef<[u8]>) -> Self {
        Self {
            pool,
            guard: JwtGuard::new(jwt_secret),
            hasher: BcryptHasher,
            community_events: Arc::new(EventDispatcher::default()),
            event_events: Arc::new(EventDispatcher::default()),
        }
    }

    pub fn accounts(&self) -> SqliteAccountRepository {
        SqliteAccountRepository::new(self.pool.clone())
    }

    pub fn communities(&self) -> SqliteCommunityRepository {
        SqliteCommunityRepository::new(self.pool.clone())
    }

    pub fn members(&self) -> SqliteCommunityMemberRepository {
        SqliteCommunityMemberRepository::new(self.pool.clone())
    }

    pub fn events(&self) -> SqliteEventRepository {
        SqliteEventRepository::new(self.pool.clone())
    }

    pub fn guard(&self) -> &JwtGuard {
        &self.guard
    }

    pub fn hasher(&self) -> &BcryptHasher {
        &self.hasher
    }

    /// Community コンテキストのドメインイベント（リスナーの登録先）
    pub fn community_events(&self) -> &EventDispatcher<CommunityDomainEvent> {
        &self.community_events
    }

    /// Event コンテキストのドメインイベント（リスナーの登録先）
    pub fn event_events(&self) -> &EventDispatcher<EventCreated> {
        &self.event_events
    }
}
