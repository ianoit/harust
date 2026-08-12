use axum::{
    http::{HeaderMap, StatusCode, Uri},
    response::{Html, IntoResponse, Response},
    Json,
};
use serde::Serialize;
use serde_json::Value;
use crate::state::AppState;

#[derive(Serialize)]
pub struct InertiaPayload {
    pub component: String,
    pub props: Value,
    pub url: String,
    pub version: String,
}

pub struct Inertia;

impl Inertia {
    /// Merender komponen Inertia.
    /// Secara otomatis akan mengembalikan HTML lengkap jika diakses langsung dari peramban,
    /// atau JSON Inertia jika diakses via XHR (SPA Navigation).
    pub fn render(
        state: &AppState,
        headers: &HeaderMap,
        uri: &Uri,
        component: &str,
        props: Value,
    ) -> Response {
        let payload = InertiaPayload {
            component: component.to_string(),
            props,
            url: uri.path().to_string(),
            version: "".to_string(),
        };

        let is_inertia = headers.get("X-Inertia").is_some();

        if is_inertia {
            // Return JSON murni untuk navigasi klien
            let mut response = Json(payload).into_response();
            response.headers_mut().insert("X-Inertia", "true".parse().unwrap());
            response.headers_mut().insert("Vary", "Accept".parse().unwrap());
            response
        } else {
            // Return HTML utuh untuk lawatan pertama (First Load)
            let serialized = serde_json::to_string(&payload).unwrap();
            let mut context = tera::Context::new();
            context.insert("page", &serialized);
            
            // Kita wajib memiliki file resources/views/app.html
            state.view.render("app.html", &context)
        }
    }
}
