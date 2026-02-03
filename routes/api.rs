use axum::{
    middleware,
    routing::{get, post},
    Router,
};
use crate::app::Http::Controllers::user_controller;
use crate::app::Providers::AppState;
use crate::app::Http::Middleware;

pub fn routes(state: AppState) -> Router<AppState> {
    
    // 1. Public Routes (No Auth)
    let public_routes = Router::new()
        .route("/login", post(login_dummy)); // Dummy login route

    // 2. Protected Routes (With Auth Middleware)
    let protected_routes = Router::new()
        .route("/users", get(user_controller::index).post(user_controller::store))
        .route("/users/:id", get(user_controller::show))
        // Apply Middleware to this group
        .route_layer(middleware::from_fn(Middleware::auth_middleware));

    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        // Global Middleware (Applied to all routes)
        .layer(middleware::from_fn(Middleware::logger_middleware))
}

async fn login_dummy() -> &'static str {
    "Login endpoint (not implemented)"
}
