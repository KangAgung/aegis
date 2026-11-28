pub mod config;
mod dto;
mod error;
mod handlers;
mod middleware;
mod routes;
mod state;
pub mod telemetry;

use axum::Router;

use crate::{config::Config, state::AppState};

pub fn build_app(config: Config) -> Router {
    routes::router(AppState::new(config))
}
