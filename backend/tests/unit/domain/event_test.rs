//! イベントのドメインモデル
use chrono::{Duration, Utc};
use meetup_backend::domain::account::AccountId;
use meetup_backend::domain::community::CommunityId;
use meetup_backend::domain::event::{
    Event, EventFormat, EventId, EventScheduleError, EventStatus, NewEvent,
};
use meetup_test_macros::describe;

fn input(starts_in_hours: i64, ends_in_hours: i64) -> NewEvent {
    let now = Utc::now();
    NewEvent {
        id: EventId::new("e"),
        community_id: CommunityId::new("c"),
        created_by: AccountId::new("a"),
        title: "t".into(),
        description: None,
        starts_at: now + Duration::hours(starts_in_hours),
        ends_at: now + Duration::hours(ends_in_hours),
        format: EventFormat::Online,
        capacity: 10,
        now,
    }
}

describe!("イベントのドメインモデル", {
    test!("正しい日時なら DRAFT で作成される", {
        let event = Event::schedule(input(1, 2)).unwrap();
        assert_eq!(event.status, EventStatus::Draft);
        assert_eq!(event.created_at, event.updated_at);
    });

    test!("過去の開始日時は拒否される", {
        assert_eq!(
            Event::schedule(input(-1, 2)),
            Err(EventScheduleError::StartsInPast)
        );
    });

    test!("現在時刻ちょうどの開始も拒否される", {
        let mut at_now = input(1, 2);
        at_now.starts_at = at_now.now;
        assert_eq!(
            Event::schedule(at_now),
            Err(EventScheduleError::StartsInPast)
        );
    });

    test!("終了が開始以前なら拒否される", {
        assert_eq!(
            Event::schedule(input(2, 2)),
            Err(EventScheduleError::EndsBeforeStart)
        );
        assert_eq!(
            Event::schedule(input(3, 2)),
            Err(EventScheduleError::EndsBeforeStart)
        );
    });
});
