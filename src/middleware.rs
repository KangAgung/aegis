use std::time::Instant;

use axum::{
    extract::Request,
    http::{HeaderName, HeaderValue},
    middleware::Next,
    response::Response,
};
use tokio::task_local;
use tracing::{Instrument, info, info_span};
use uuid::Uuid;

const TRACE_ID_HEADER: HeaderName = HeaderName::from_static("x-trace-id");

task_local! {
    static TRACE_ID: Uuid;
}

pub fn current_trace_id() -> Uuid {
    TRACE_ID.try_with(|id| *id).unwrap_or_default()
}

pub async fn trace_id(request: Request, next: Next) -> Response {
    let id = Uuid::now_v7();
    let span = info_span!(
        "request",
        trace_id = %id,
        method = %request.method(),
        path = %request.uri().path(),
    );

    let started = Instant::now();

    let mut response = TRACE_ID
        .scope(id, next.run(request))
        .instrument(span.clone())
        .await;

    info!(
        parent: &span,
        status = response.status().as_u16(),
        latency_ms = started.elapsed().as_secs_f64() * 1000.0,
        "request finished"
    );

    let value = HeaderValue::from_str(&id.to_string()).expect("a UUID is a valid header value");
    response.headers_mut().insert(TRACE_ID_HEADER, value);
    response
}
