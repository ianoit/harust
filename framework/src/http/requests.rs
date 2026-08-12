use axum::{
    async_trait,
    extract::{rejection::JsonRejection, FromRequest, Request},
    Json,
};
use serde::de::DeserializeOwned;
use validator::Validate;

use crate::exceptions::AppError;

/// Extractor ajaib ala Laravel FormRequest.
/// Memastikan bahwa JSON yang masuk telah di-parse dan lolos aturan validasi.
#[derive(Debug, Clone, Copy, Default)]
pub struct ValidatedForm<T>(pub T);

#[async_trait]
impl<T, S> FromRequest<S> for ValidatedForm<T>
where
    T: DeserializeOwned + Validate,
    S: Send + Sync,
    Json<T>: FromRequest<S, Rejection = JsonRejection>,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        // Parsing JSON. Jika format salah, balaskan HTTP 400 Bad Request
        let Json(value) = Json::<T>::from_request(req, state)
            .await
            .map_err(|err| AppError::BadRequest(err.to_string()))?; 

        // Otomatis memvalidasi layaknya Laravel $request->validate()
        // Jika gagal, akan dibalas dengan HTTP 422 JSON format ala Laravel
        value.validate().map_err(AppError::Validation)?;

        Ok(ValidatedForm(value))
    }
}
