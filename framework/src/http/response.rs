use axum::{
    response::{Html, IntoResponse, Response as AxumResponse},
    Json,
};
use serde::Serialize;
use serde_json::json;

use crate::exceptions::AppError;

/// Tipe kembalian universal untuk semua method Controller.
/// Tidak perlu memikirkan Result rumit lagi!
pub type Response = Result<AxumResponse, AppError>;

/// Helper untuk merender HTML View (Simulasi untuk Blade/Twig)
pub fn view(template: &str) -> AxumResponse {
    // Pada aplikasi nyata, kita akan menggunakan Askama atau Tera di sini
    Html(format!("<h1>Rendered View: {}</h1><p>Template ini siap dihubungkan ke View Engine</p>", template)).into_response()
}

/// Helper untuk mengembalikan JSON standar (seperti response()->json())
pub fn json_response<T: Serialize>(data: T) -> AxumResponse {
    Json(data).into_response()
}

/// Helper untuk Inertia.js
pub struct Inertia;

impl Inertia {
    /// Merender komponen frontend (React/Vue/Svelte) via Inertia Protocol
    pub fn render<T: Serialize>(component: &str, props: T) -> AxumResponse {
        // Di aplikasi nyata, kita mengecek header `X-Inertia`.
        // Jika request SPA (fetch), kita kembalikan JSON.
        // Jika request awal, kita kembalikan root HTML template.
        // Di sini kita mensimulasikan respons JSON Inertia.
        Json(json!({
            "component": component,
            "props": props,
            "url": "/",
            "version": "1.0"
        })).into_response()
    }
}
