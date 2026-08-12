use axum::{
    extract::{Request, State},
    middleware::Next,
    response::IntoResponse,
};
use std::time::Instant;
use crate::state::AppState;
use crate::telescope::TelescopeEntry;
use chrono::Utc;

pub async fn telescope_logger(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> impl IntoResponse {
    let start_time = Instant::now();
    let method = req.method().to_string();
    let uri = req.uri().to_string();
    
    // We could extract IP from headers, but for simplicity we just set None or a placeholder
    // If you use axum-client-ip or similar, you can extract it from extensions.
    let ip = None;

    // Run the actual request handler
    let response = next.run(req).await;

    // After the request
    let duration = start_time.elapsed();
    let status = response.status().as_u16();
    let duration_ms = duration.as_secs_f64() * 1000.0;

    // Only log if it's NOT the telescope dashboard itself (to prevent infinite looping of logs)
    if !uri.starts_with("/harust/telescope") {
        let entry = TelescopeEntry {
            method,
            uri,
            status,
            duration_ms,
            ip,
            created_at: Utc::now(),
        };
        
        state.telescope.record(entry);
    }

    response
}
