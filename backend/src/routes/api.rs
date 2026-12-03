use ferro::{Router, delete, get, group, patch, post};

use super::action;
use crate::app::http::controllers::{
    auth_controller, community_controller, community_event_controller, community_member_controller,
    member_application_controller,
};
use crate::app::providers::AppState;

pub fn routes(router: Router, state: &AppState) -> Router {
    let s = state;
    let router = group!("/auth", {
        post!("/register", action(s, auth_controller::register)),
        post!("/login", action(s, auth_controller::login)),
        get!("/me", action(s, auth_controller::me)),
    })
    .register(router);
    let router = get!("/communities", action(s, community_controller::index)).register(router);
    let router = post!("/communities", action(s, community_controller::store)).register(router);
    let router = get!("/communities/{id}", action(s, community_controller::show)).register(router);
    group!("/communities/{id}", {
        // Member
        get!("/members", action(s, community_member_controller::index)),
        post!("/members", action(s, community_member_controller::store)),
        delete!("/members/me", action(s, community_member_controller::destroy_me)),
        delete!("/members/{memberId}", action(s, community_member_controller::destroy)),
        patch!("/members/{memberId}/approve", action(s, member_application_controller::approve)),
        patch!("/members/{memberId}/reject", action(s, member_application_controller::reject)),
        // Event
        get!("/events", action(s, community_event_controller::index)),
        post!("/events", action(s, community_event_controller::store)),
    })
    .register(router)
}
