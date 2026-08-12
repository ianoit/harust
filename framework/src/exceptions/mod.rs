use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use sea_orm::DbErr;
use serde_json::json;
use thiserror::Error;
use validator::ValidationErrors;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database Error: {0}")]
    Database(#[from] DbErr),

    #[error("Validation Error: {0}")]
    Validation(#[from] ValidationErrors),

    #[error("Not Found: {0}")]
    NotFound(String),
    
    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Bad Request: {0}")]
    BadRequest(String),

    #[error("Internal Server Error: {0}")]
    InternalError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // Special case for Validation to perfectly match Laravel's 422 JSON response
        if let AppError::Validation(err) = &self {
            let mut errors_map = serde_json::Map::new();
            for (field, field_errors) in err.field_errors() {
                let messages: Vec<serde_json::Value> = field_errors.iter().map(|e| {
                    let msg = e.message.as_ref().map(|cow| cow.to_string()).unwrap_or_else(|| "Invalid value".to_string());
                    serde_json::Value::String(msg)
                }).collect();
                errors_map.insert(field.to_string(), serde_json::Value::Array(messages));
            }

            let body = Json(json!({
                "message": "The given data was invalid.",
                "errors": errors_map
            }));
            return (StatusCode::UNPROCESSABLE_ENTITY, body).into_response();
        }

        let (status, error_message) = match &self {
            AppError::Database(err) => {
                tracing::error!("Database error: {:?}", err);
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string())
            }
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.to_string()),
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg.to_string()),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg.to_string()),
            AppError::InternalError(msg) => {
                tracing::error!("Internal error: {}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string())
            }
            _ => (StatusCode::INTERNAL_SERVER_ERROR, "Unknown error".to_string())
        };

        let body = Json(json!({
            "message": error_message,
        }));

        (status, body).into_response()
    }
}
