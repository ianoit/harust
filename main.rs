mod app;
mod config;
mod database;
mod routes;

use axum::Router;
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use sea_orm::DatabaseConnection;
use crate::app::Providers::AppState;

#[tokio::main]
async fn main() {
    // 1. Bootstrap: Env & Logger
    dotenvy::dotenv().ok();
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "harust=debug,tower_http=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // 2. Database Connection (Service Provider)
    // We force a panic here because the API cannot run without DB.
    // In Laravel this happens deep inside Illuminate\Database.
    let db_conn = database::connect().await.expect("Fatal: Could not connect to database");

    // 3. Dependency Injection Container (AppState)
    let app_state = AppState {
        db: db_conn,
    };

    // 4. Register Routes
    // prefix /api -> routes/api.rs
    // prefix /     -> routes/web.rs
    let app = Router::new()
        .nest("/api", routes::api::routes(app_state.clone()))
        //.merge(routes::web::routes()) // Web routes can be added here
        .with_state(app_state);

    // 5. Run Kernel
    let addr = SocketAddr::from(([127, 0, 0, 1], 8000));
    tracing::info!("Harust Framework running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
