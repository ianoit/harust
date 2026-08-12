use axum::{
    extract::{FromRef, FromRequestParts},
    http::request::Parts,
    Json,
};
use sea_orm::DatabaseConnection;
use serde_json::Value;

use crate::state::AppState;
use crate::exceptions::AppError;

/// Tipe kembalian standar yang sangat rapi untuk Controller
pub type JsonResponse = Result<Json<Value>, AppError>;

/// Helper untuk mereturn JSON dengan cepat (seperti response()->json() di Laravel)
pub fn json_response<T: serde::Serialize>(data: T) -> Json<Value> {
    Json(serde_json::json!(data))
}

/// Extractor kustom yang bertindak seperti Facade/Service Container
/// Pemula cukup memanggil `app: Harust` di parameter fungsi Controller
pub struct Harust {
    pub state: AppState,
}

impl Harust {
    /// Akses cepat ke koneksi default database
    pub fn db(&self) -> &DatabaseConnection {
        &self.state.db.default
    }
}

#[axum::async_trait]
impl<S> FromRequestParts<S> for Harust
where
    S: Send + Sync,
    AppState: axum::extract::FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(_parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app_state = AppState::from_ref(state);
        Ok(Harust { state: app_state })
    }
}
