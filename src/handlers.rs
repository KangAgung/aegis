use crate::{dto::ApiOk, error::AppError};

pub async fn health() -> ApiOk<()> {
    ApiOk(())
}

pub async fn not_found() -> AppError {
    AppError::NotFound
}

pub async fn method_not_allowed() -> AppError {
    AppError::MethodNotAllowed
}
