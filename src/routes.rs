use axum::{Router, middleware::from_fn, routing::get};

use crate::{handlers, middleware, state::AppState};

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(handlers::health))
        .fallback(handlers::not_found)
        .method_not_allowed_fallback(handlers::method_not_allowed)
        .layer(from_fn(middleware::trace_id))
        .with_state(state)
}
