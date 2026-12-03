use ferro::{Router, get};

use super::action;
use crate::app::http::controllers::system_controller;
use crate::app::providers::AppState;

pub fn routes(router: Router, state: &AppState) -> Router {
    let router = get!("/health", action(state, system_controller::health)).register(router);
    let router = get!(
        "/openapi.json",
        action(state, system_controller::openapi_json)
    )
    .register(router);
    get!("/docs", action(state, system_controller::docs)).register(router)
}
