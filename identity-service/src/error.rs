use thiserror::Error;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error")]
    DatabaseError(sqlx::Error),
    #[error("Encryption error")]
    EncryptionError,
    #[error("Decryption error")]
    DecryptionError,
    #[error("Serialization error")]
    SerializationError,
    #[error("Invalid signature format")]
    InvalidSignatureFormat,
    #[error("Not found")]
    NotFound,
    #[error("Unauthorized")]
    Unauthorized,
    #[error("Internal server error")]
    InternalError,
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::DatabaseError(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::DatabaseError(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database conflict"),
            AppError::EncryptionError => (StatusCode::INTERNAL_SERVER_ERROR, "Key encryption failed"),
            AppError::DecryptionError => (StatusCode::INTERNAL_SERVER_ERROR, "Key decryption failed"),
            AppError::SerializationError => (StatusCode::BAD_REQUEST, "Payload serialization failed"),
            AppError::InvalidSignatureFormat => (StatusCode::BAD_REQUEST, "Invalid signature encoding"),
            AppError::NotFound => (StatusCode::NOT_FOUND, "Resource not found"),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized"),
            AppError::InternalError => (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
        };

        let body = Json(json!({
            "error": error_message
        }));

        (status, body).into_response()
    }
}
