use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use thiserror::Error;

use crate::dto::{Envelope, ErrorBody, FieldError, Meta};

#[derive(Debug, Error)]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "not yet implemented")
)]
pub enum AppError {
    #[error("validation_error")]
    Validation(Vec<FieldError>),

    #[error("not_found")]
    NotFound,

    #[error("method_not_allowed")]
    MethodNotAllowed,

    #[error("service_unavailable")]
    ServiceUnavailable(#[source] anyhow::Error),

    #[error("internal_error")]
    Internal(#[source] anyhow::Error),
}

impl AppError {
    fn status(&self) -> StatusCode {
        match self {
            Self::Validation(_) => StatusCode::BAD_REQUEST,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::ServiceUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn code(&self) -> &'static str {
        match self {
            Self::Validation(_) => "validation_error",
            Self::NotFound => "not_found",
            Self::MethodNotAllowed => "method_not_allowed",
            Self::ServiceUnavailable(_) => "service_unavailable",
            Self::Internal(_) => "internal_error",
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match &self {
            Self::ServiceUnavailable(err) => {
                tracing::warn!(error = ?err, "dependency unavailable")
            }
            Self::Internal(err) => tracing::error!(error = ?err, "internal error"),
            _ => {}
        }

        let status = self.status();
        let code = self.code();
        let fields = match self {
            Self::Validation(fields) => Some(fields),
            _ => None,
        };

        let body = Envelope::<()> {
            data: None,
            error: Some(ErrorBody {
                code,
                fields,
                retry_after: None,
            }),
            meta: Meta::current(),
        };
        (status, Json(body)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;
    use serde_json::{Value, json};

    use super::*;

    async fn render(err: AppError) -> (StatusCode, Value) {
        let response = err.into_response();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn validation_error_lists_fields() {
        let err = AppError::Validation(vec![FieldError {
            field: "email".to_owned(),
            code: "invalid_email",
        }]);
        let (status, body) = render(err).await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["data"], Value::Null);
        assert_eq!(
            body["error"],
            json!({
                "code": "validation_error",
                "fields": [{ "field": "email", "code": "invalid_email" }]
            })
        );
    }

    #[tokio::test]
    async fn internal_error_hides_the_cause() {
        let err = AppError::Internal(anyhow::anyhow!("connection refused to 10.0.0.5"));
        let (status, body) = render(err).await;

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["error"], json!({ "code": "internal_error" }));
        assert!(!body.to_string().contains("10.0.0.5"));
    }

    #[tokio::test]
    async fn service_unavailable_is_503() {
        let err = AppError::ServiceUnavailable(anyhow::anyhow!("valkey timeout"));
        let (status, body) = render(err).await;

        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["error"]["code"], "service_unavailable");
    }
}
