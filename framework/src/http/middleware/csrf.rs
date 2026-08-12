use axum::{
    extract::Request,
    middleware::Next,
    response::{IntoResponse, Response},
    http::{Method, StatusCode},
};
use rand::{distributions::Alphanumeric, Rng};
use tower_sessions::Session;

pub async fn csrf_middleware(
    session: Session,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path();
    
    // Bypass CSRF untuk rute API
    if path.starts_with("/api") {
        return next.run(req).await;
    }

    let method = req.method().clone();
    
    // Metode aman: Pastikan token CSRF ada di sesi
    if method == Method::GET || method == Method::HEAD || method == Method::OPTIONS {
        let existing_token: Option<String> = session.get("csrf_token").await.unwrap_or(None);
        if existing_token.is_none() {
            let new_token: String = rand::thread_rng()
                .sample_iter(&Alphanumeric)
                .take(32)
                .map(char::from)
                .collect();
            let _ = session.insert("csrf_token", new_token).await;
        }
        return next.run(req).await;
    }
    
    // Metode tidak aman (POST, PUT, DELETE, PATCH): Verifikasi CSRF Token
    let session_token: Option<String> = session.get("csrf_token").await.unwrap_or(None);
    
    if let Some(session_token) = session_token {
        let header_token = req.headers()
            .get("X-CSRF-TOKEN")
            .and_then(|h| h.to_str().ok());
            
        if let Some(header_token) = header_token {
            if header_token == session_token {
                // Token valid! Lanjutkan request
                return next.run(req).await;
            } else {
                tracing::warn!("CSRF Token mismatch for path: {}", path);
            }
        } else {
            tracing::warn!("Missing X-CSRF-TOKEN header for path: {}", path);
        }
    } else {
        tracing::warn!("No CSRF token in session for path: {}", path);
    }
    
    // Jika verifikasi gagal, tolak dengan 403 Forbidden
    (
        StatusCode::FORBIDDEN,
        "CSRF Token mismatch or missing."
    ).into_response()
}
