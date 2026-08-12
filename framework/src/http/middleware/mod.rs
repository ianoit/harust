use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};

pub mod error;
pub mod csrf;
pub mod telescope_middleware;

pub use error::*;
pub use csrf::*;

use crate::exceptions::AppError;
use crate::http::auth::Auth;
use crate::state::AppState;

// Middleware untuk mem-blokir akses jika JWT tidak valid (seperti auth:api di Laravel)
pub async fn api_auth_middleware(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    // Mengekstrak Bearer Token
    let token = headers.get("Authorization")
        .and_then(|h| h.to_str().ok())
        .filter(|h| h.starts_with("Bearer "))
        .map(|h| h[7..].trim())
        .ok_or_else(|| AppError::Unauthorized("Missing or invalid token format".into()))?;

    // Verifikasi Token menggunakan Auth Module (akan error jika kedaluwarsa/salah)
    let claims = Auth::verify_token(token, &state.config.jwt_secret)?;

    // Sisipkan User ID ke dalam siklus Request jika sewaktu-waktu dibutuhkan
    request.extensions_mut().insert(claims.sub);

    Ok(next.run(request).await)
}

// Middleware untuk mem-blokir akses jika Sesi (Web) tidak valid (seperti auth:web di Laravel)
pub async fn web_auth_middleware(
    session: tower_sessions::Session,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let user_id: Option<i32> = session.get("auth_user_id").await
        .map_err(|e| AppError::InternalError(e.to_string()))?;
        
    if let Some(id) = user_id {
        // Sisipkan User ID ke dalam siklus Request jika sewaktu-waktu dibutuhkan
        request.extensions_mut().insert(id);
        Ok(next.run(request).await)
    } else {
        // Jika belum login, tolak akses. Global Error Handler akan menangani respons (misal 401).
        Err(AppError::Unauthorized("Akses ditolak. Anda belum login.".into()))
    }
}

// Example Logging Middleware
pub async fn logger_middleware(
    request: Request,
    next: Next,
) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();
    
    tracing::info!("-> {} {}", method, uri);
    
    let response = next.run(request).await;
    
    tracing::info!("<- {} {} [{}]", method, uri, response.status());
    
    response
}

// Security Headers Middleware (Helmet-like)
pub async fn security_headers_middleware(
    request: Request,
    next: Next,
) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    
    headers.insert("X-Content-Type-Options", "nosniff".parse().unwrap());
    headers.insert("X-Frame-Options", "DENY".parse().unwrap());
    headers.insert("X-XSS-Protection", "1; mode=block".parse().unwrap());
    headers.insert("Strict-Transport-Security", "max-age=31536000; includeSubDomains".parse().unwrap());
    headers.insert("Content-Security-Policy", "default-src 'self'".parse().unwrap());
    headers.insert("Referrer-Policy", "strict-origin-when-cross-origin".parse().unwrap());

    response
}
