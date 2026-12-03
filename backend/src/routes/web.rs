use axum::Router;
use axum::routing::get;

use crate::app::http::controllers::system_controller;
use crate::app::providers::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(system_controller::health))
        .route("/openapi.json", get(system_controller::openapi_json))
        .route("/docs", get(system_controller::docs))
}
