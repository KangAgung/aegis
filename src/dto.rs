use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use uuid::Uuid;

use crate::middleware::current_trace_id;

#[derive(Serialize)]
pub struct Envelope<T> {
    pub data: Option<T>,
    pub error: Option<ErrorBody>,
    pub meta: Meta,
}

#[derive(Serialize)]
pub struct Meta {
    pub trace_id: Uuid,
}

impl Meta {
    pub fn current() -> Self {
        Self {
            trace_id: current_trace_id(),
        }
    }
}

#[derive(Serialize)]
pub struct ErrorBody {
    pub code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<FieldError>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct FieldError {
    pub field: String,
    pub code: &'static str,
}

pub struct ApiOk<T>(pub T);

impl<T: Serialize> IntoResponse for ApiOk<T> {
    fn into_response(self) -> Response {
        let body = Envelope {
            data: Some(self.0),
            error: None,
            meta: Meta::current(),
        };
        (StatusCode::OK, Json(body)).into_response()
    }
}
