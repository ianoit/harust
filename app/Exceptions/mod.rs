use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;
use validator::ValidationErrors;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Validation Error")]
    Validation(ValidationErrors),
    
    #[error("Resource Not Found")]
    NotFound,
    
    #[error("Database Error")]
    Database(#[from] sea_orm::DbErr),
    
    #[error("Internal Server Error")]
    InternalError(#[from] anyhow::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message, details) = match self {
            AppError::Validation(e) => (
                StatusCode::UNPROCESSABLE_ENTITY, 
                "Validation Error".to_string(),
                serde_json::to_value(&e).unwrap_or(json!(null))
            ),
            AppError::NotFound => (
                StatusCode::NOT_FOUND, 
                "Resource Not Found".to_string(), 
                json!(null)
            ),
            AppError::Database(e) => {
                // Jangan expose raw DB error di production!
                tracing::error!("Database error: {:?}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR, 
                    "Database Error".to_string(), 
                    json!(null)
                )
            },
            AppError::InternalError(e) => {
                tracing::error!("Internal error: {:?}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR, 
                    "Internal Server Error".to_string(), 
                    json!(null)
                )
            },
        };

        let body = Json(json!({
            "status": "error",
            "message": error_message,
            "errors": details
        }));

        (status, body).into_response()
    }
}
