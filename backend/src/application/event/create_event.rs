use crate::domain::community::CommunityRepository;
use crate::domain::event::{Event, EventCreated, EventRepository, EventScheduleError, NewEvent};
use crate::domain::shared::EventDispatcher;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreateEventError {
    CommunityNotFound,
    Schedule(EventScheduleError),
    Internal,
}

crate::application::internal_on_repository_error!(CreateEventError);

/// イベント作成: コミュニティの存在確認 → DRAFT で生成 → 保存 → EventCreated。
/// 作成権限（OWNER / ADMIN）は呼び出し側（Policy）で確認済みであること。
pub struct CreateEvent<'a, C, E> {
    pub communities: &'a C,
    pub events: &'a E,
    pub dispatcher: &'a EventDispatcher<EventCreated>,
}

impl<C: CommunityRepository, E: EventRepository> CreateEvent<'_, C, E> {
    pub async fn execute(&self, input: NewEvent) -> Result<Event, CreateEventError> {
        self.communities
            .find_by_id(&input.community_id)
            .await?
            .ok_or(CreateEventError::CommunityNotFound)?;

        let event = Event::schedule(input).map_err(CreateEventError::Schedule)?;
        self.events.save(&event).await?;
        self.dispatcher.dispatch(&EventCreated {
            event_id: event.id.clone(),
            community_id: event.community_id.clone(),
            created_by: event.created_by.clone(),
            title: event.title.clone(),
            occurred_at: event.created_at,
        });
        Ok(event)
    }
}
