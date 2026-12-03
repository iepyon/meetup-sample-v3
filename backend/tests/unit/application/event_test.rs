//! Event の Action（作成・一覧）
use std::sync::{Arc, Mutex};

use chrono::Duration;
use meetup_backend::application::community::{CreateCommunity, CreateCommunityCommand};
use meetup_backend::application::event::{
    CreateEvent, CreateEventError, ListEvents, ListEventsError,
};
use meetup_backend::domain::account::AccountId;
use meetup_backend::domain::community::{
    CommunityCategory, CommunityId, CommunityVisibility, MemberId,
};
use meetup_backend::domain::event::{
    EventCreated, EventFormat, EventId, EventScheduleError, NewEvent,
};
use meetup_backend::domain::shared::{EventDispatcher, Page};
use meetup_test_macros::describe;

use super::fakes::InMemoryDatabase;

async fn seed_community(db: &InMemoryDatabase, visibility: CommunityVisibility) {
    CreateCommunity {
        communities: db,
        events: &EventDispatcher::default(),
    }
    .execute(CreateCommunityCommand {
        id: CommunityId::new("c1"),
        owner_member_id: MemberId::new("owner-member"),
        account_id: AccountId::new("owner"),
        name: "rust".into(),
        description: None,
        category: CommunityCategory::Tech,
        visibility,
        now: InMemoryDatabase::now(),
    })
    .await
    .unwrap();
}

fn new_event(community: &str, starts_in_hours: i64) -> NewEvent {
    let now = InMemoryDatabase::now();
    NewEvent {
        id: EventId::new("e1"),
        community_id: CommunityId::new(community),
        created_by: AccountId::new("owner"),
        title: "もくもく会".into(),
        description: None,
        starts_at: now + Duration::hours(starts_in_hours),
        ends_at: now + Duration::hours(starts_in_hours + 2),
        format: EventFormat::Online,
        capacity: 10,
        now,
    }
}

describe!("Event の Action", {
    test!(
        "作成すると DRAFT で保存し EventCreated を発行する",
        async {
            let db = InMemoryDatabase::default();
            seed_community(&db, CommunityVisibility::Public).await;
            let dispatcher = EventDispatcher::<EventCreated>::default();
            let log = Arc::new(Mutex::new(Vec::new()));
            let sink = Arc::clone(&log);
            dispatcher.listen(move |e| sink.lock().unwrap().push(e.event_id.clone()));

            let event = CreateEvent {
                communities: &db,
                events: &db,
                dispatcher: &dispatcher,
            }
            .execute(new_event("c1", 24))
            .await
            .unwrap();
            assert_eq!(db.events.lock().unwrap().len(), 1);
            assert_eq!(*log.lock().unwrap(), vec![event.id]);
        }
    );

    test!(
        "存在しないコミュニティには作成できない",
        async {
            let db = InMemoryDatabase::default();
            let result = CreateEvent {
                communities: &db,
                events: &db,
                dispatcher: &EventDispatcher::default(),
            }
            .execute(new_event("missing", 24))
            .await;
            assert_eq!(result.err(), Some(CreateEventError::CommunityNotFound));
        }
    );

    test!(
        "日程の不変条件違反はそのまま返し、保存しない",
        async {
            let db = InMemoryDatabase::default();
            seed_community(&db, CommunityVisibility::Public).await;
            let result = CreateEvent {
                communities: &db,
                events: &db,
                dispatcher: &EventDispatcher::default(),
            }
            .execute(new_event("c1", -1))
            .await;
            assert_eq!(
                result.err(),
                Some(CreateEventError::Schedule(EventScheduleError::StartsInPast))
            );
            assert!(db.events.lock().unwrap().is_empty());
        }
    );

    test!(
        "非公開コミュニティのイベント一覧は ACTIVE メンバー以外に CommunityNotFound",
        async {
            let db = InMemoryDatabase::default();
            seed_community(&db, CommunityVisibility::Private).await;
            let list = ListEvents {
                communities: &db,
                members: &db,
                events: &db,
            };
            let id = CommunityId::new("c1");
            let result = list.execute(&id, None, Page::default()).await;
            assert_eq!(result.err(), Some(ListEventsError::CommunityNotFound));
            let as_owner = list
                .execute(&id, Some(&AccountId::new("owner")), Page::default())
                .await;
            assert!(as_owner.is_ok());
        }
    );

    test!("DRAFT は作成者にだけ見える", async {
        let db = InMemoryDatabase::default();
        seed_community(&db, CommunityVisibility::Public).await;
        CreateEvent {
            communities: &db,
            events: &db,
            dispatcher: &EventDispatcher::default(),
        }
        .execute(new_event("c1", 24))
        .await
        .unwrap();
        let list = ListEvents {
            communities: &db,
            members: &db,
            events: &db,
        };
        let id = CommunityId::new("c1");
        assert_eq!(
            list.execute(&id, None, Page::default())
                .await
                .unwrap()
                .total,
            0
        );
        let mine = list
            .execute(&id, Some(&AccountId::new("owner")), Page::default())
            .await
            .unwrap();
        assert_eq!(mine.total, 1);
    });
});
