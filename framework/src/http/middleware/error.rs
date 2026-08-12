use axum::{
    extract::{Request, State},
    middleware::Next,
    response::{IntoResponse, Response},
    http::{StatusCode, header},
};
use std::sync::Arc;
use crate::state::AppState;
use tera::Context;

pub async fn not_found_fallback(
    State(state): State<Arc<AppState>>,
    req: Request,
) -> Response {
    let accepts_html = req.headers()
        .get(header::ACCEPT)
        .and_then(|h| h.to_str().ok())
        .map(|s| s.contains("text/html"))
        .unwrap_or(false);

    if accepts_html {
        let mut ctx = Context::new();
        ctx.insert("code", &404);
        ctx.insert("message", "Halaman yang Anda cari tidak ditemukan.");
        
        let mut res = state.view.render("errors/error.html", &ctx);
        *res.status_mut() = StatusCode::NOT_FOUND;
        return res;
    }

    (
        StatusCode::NOT_FOUND,
        axum::Json(serde_json::json!({
            "status": "error",
            "message": "Not Found"
        })),
    ).into_response()
}

pub async fn global_error_handler(
    State(state): State<Arc<AppState>>,
    req: Request,
    next: Next,
) -> Response {
    let accepts_html = req.headers()
        .get(header::ACCEPT)
        .and_then(|h| h.to_str().ok())
        .map(|s| s.contains("text/html"))
        .unwrap_or(false);

    let response = next.run(req).await;
    let status = response.status();

    if status.is_client_error() || status.is_server_error() {
        // Jangan timpa jika respons sudah berupa HTML (mungkin dari internal handler)
        let is_html_response = response.headers()
            .get(header::CONTENT_TYPE)
            .and_then(|h| h.to_str().ok())
            .map(|s| s.contains("text/html"))
            .unwrap_or(false);
            
        if accepts_html && !is_html_response {
            let mut ctx = Context::new();
            ctx.insert("code", &status.as_u16());
            
            let message = if status.is_server_error() {
                "Terjadi kesalahan internal pada server."
            } else if status == StatusCode::UNPROCESSABLE_ENTITY {
                "Data yang dikirimkan tidak valid."
            } else if status == StatusCode::UNAUTHORIZED {
                "Anda tidak memiliki akses (Unauthorized)."
            } else {
                "Terjadi kesalahan pada permintaan Anda."
            };
            
            ctx.insert("message", message);
            
            let mut html_res = state.view.render("errors/error.html", &ctx);
            *html_res.status_mut() = status;
            return html_res;
        }
    }

    response
}
