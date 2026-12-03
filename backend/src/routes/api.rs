use axum::Router;
use axum::routing::{delete, get, patch, post};

use crate::app::http::controllers::{
    auth_controller, community_controller, community_event_controller, community_member_controller,
    member_application_controller,
};
use crate::app::providers::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        // Auth
        .route("/auth/register", post(auth_controller::register))
        .route("/auth/login", post(auth_controller::login))
        .route("/auth/me", get(auth_controller::me))
        // Community
        .route(
            "/communities",
            get(community_controller::index).post(community_controller::store),
        )
        .route("/communities/{id}", get(community_controller::show))
        // Member
        .route(
            "/communities/{id}/members",
            get(community_member_controller::index).post(community_member_controller::store),
        )
        .route(
            "/communities/{id}/members/me",
            delete(community_member_controller::destroy_me),
        )
        .route(
            "/communities/{id}/members/{memberId}",
            delete(community_member_controller::destroy),
        )
        .route(
            "/communities/{id}/members/{memberId}/approve",
            patch(member_application_controller::approve),
        )
        .route(
            "/communities/{id}/members/{memberId}/reject",
            patch(member_application_controller::reject),
        )
        // Event
        .route(
            "/communities/{id}/events",
            get(community_event_controller::index).post(community_event_controller::store),
        )
}
