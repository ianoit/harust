use axum::{
    routing::{get, post},
    Router,
    extract::{State, Path},
    response::IntoResponse,
};
use harust_framework::state::AppState;
use std::sync::Arc;
use axum::extract::ws::{WebSocketUpgrade, WebSocket, Message};

pub fn routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/", get(welcome_page))
        .route("/health", get(health_check))
        .route("/users", get(crate::app::Http::Controllers::user_controller::index))
        .route("/login", post(crate::app::Http::Controllers::auth_controller::login_api))
        .route("/protected", get(crate::app::Http::Controllers::auth_controller::protected_api))
        .route("/ws/:channel", get(ws_handler))
}

async fn health_check(State(state): State<AppState>) -> impl IntoResponse {
    // Memastikan koneksi database hidup
    let _ = state.db.default.ping().await;
    "Harust API is running!"
}

pub async fn welcome_page(
    headers: axum::http::HeaderMap,
    uri: axum::http::Uri,
    State(state): State<AppState>,
) -> impl IntoResponse {
    harust_framework::inertia::Inertia::render(
        &state,
        &headers,
        &uri,
        "Welcome",
        serde_json::json!({
            "version": "1.0.0"
        }),
    )
}

/// Handler untuk WebSockets
async fn ws_handler(
    ws: WebSocketUpgrade,
    Path(channel): Path<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, channel, state))
}

async fn handle_socket(mut socket: WebSocket, channel: String, state: AppState) {
    let mut rx = state.broadcaster.subscribe(&channel).await;
    
    // Tembakkan event bahwa user connect (opsional)
    // state.broadcaster.broadcast(&channel, "A user joined!").await;

    // Loop untuk mendengarkan pesan dari Broadcaster dan mengirimkannya ke browser
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if socket.send(Message::Text(msg)).await.is_err() {
                break;
            }
        }
    });
    
    // Tunggu sampai socket ditutup
    let _ = send_task.await;
}
