use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("account not found")]
    AccountNotFound,
    #[error("insufficient funds")]
    InsufficientFunds,
    #[error("invalid amount: {0}")]
    InvalidAmount(String),
    #[error("same account")]
    SameAccount,
    #[error("idempotency conflict: transaction already rejected")]
    IdempotencyConflict,
    #[error("db error: {0}")]
    Db(#[from] sqlx::Error),
    #[error("internal: {0}")]
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = match &self {
            AppError::AccountNotFound => (StatusCode::NOT_FOUND, "ACCOUNT_NOT_FOUND"),
            AppError::InsufficientFunds => (StatusCode::CONFLICT, "INSUFFICIENT_FUNDS"),
            AppError::InvalidAmount(_) => (StatusCode::BAD_REQUEST, "INVALID_AMOUNT"),
            AppError::SameAccount => (StatusCode::BAD_REQUEST, "SAME_ACCOUNT"),
            AppError::IdempotencyConflict => (StatusCode::CONFLICT, "IDEMPOTENCY_CONFLICT"),
            AppError::Db(_) | AppError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL"),
        };
        tracing::error!(error = %self, "request failed");
        (status, Json(json!({ "error": code, "message": self.to_string() }))).into_response()
    }
}