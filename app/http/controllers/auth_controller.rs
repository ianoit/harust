use axum::response::IntoResponse;

pub async fn login_api() -> impl IntoResponse {
    "Login endpoint"
}

pub async fn protected_api() -> impl IntoResponse {
    "Protected endpoint"
}
