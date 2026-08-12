pub mod app;
pub mod routes;
pub mod database;

use axum::Router;
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use harust_framework::state::AppState;
use harust_framework::config::AppConfig;
use axum::{
    routing::{get, post},
};
use tower_http::cors::{Any, CorsLayer};
use tower::limit::ConcurrencyLimitLayer;

rust_i18n::i18n!("lang", fallback = "en");

#[tokio::main]
async fn main() {
    // 1. Bootstrap: Env & Logger
    dotenvy::dotenv().ok();
    
    // Pastikan direktori log ada
    std::fs::create_dir_all("storage/logs").unwrap_or_default();
    
    // Setup File Appender (Daily)
    let file_appender = tracing_appender::rolling::daily("storage/logs", "harust.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    
    let stdout_log = tracing_subscriber::fmt::layer()
        .pretty();
        
    let file_log = tracing_subscriber::fmt::layer()
        .with_writer(non_blocking)
        .with_ansi(false); // Jangan tulis escape code warna ANSI ke file
        
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "harust=info,tower_http=info".into())
        ))
        .with(stdout_log)
        .with(file_log)
        .init();

    // 1.5 Load AppConfig
    let config = harust_framework::config::AppConfig::new();

    // 2. Database Connection (Service Provider)
    let db_conn = harust_framework::database::connect().await.expect("Fatal: Could not connect to database");

    let mut storage = harust_framework::storage::StorageManager::new();
    let local_driver = Box::new(harust_framework::storage::local::LocalDriver::new("storage/app/public"));
    storage.extend("local", local_driver);
    
    // Uncomment to use Amazon S3 in production:
    // let s3_driver = Box::new(harust_framework::storage::s3::S3Driver::new(
    //     "your-bucket-name", 
    //     "ap-southeast-1", 
    //     "AWS_ACCESS_KEY", 
    //     "AWS_SECRET_KEY"
    // ));
    // storage.extend("s3", s3_driver);
    // storage = harust_framework::storage::StorageManager::new(); // switch default? Not needed, just set default manually if implemented, or change extend logic.
    // Actually, to make S3 default:
    // storage.extend("s3", s3_driver);
    // storage.default = "s3".to_string(); // Assuming we make it public or add a method.


    // 2.6.5 Initialize Redis Manager (Move to here so it can be used by cache and others)
    let redis_url = std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_string());
    let redis_manager = harust_framework::redis::RedisManager::new(&redis_url)
        .expect("Failed to connect to Redis");
    let redis_manager = std::sync::Arc::new(redis_manager);

    // 2.7 Queue Setup (Redis Worker)
    let queue_driver = Box::new(harust_framework::queue::redis::RedisQueueDriver::new(redis_manager.clone(), "harust_queue"));
    let queue_manager = harust_framework::queue::QueueManager::new(queue_driver);
    let queue = std::sync::Arc::new(queue_manager);

    // 2.8 Cache Setup
    let mut cache_manager = harust_framework::cache::CacheManager::new();
    let memory_driver = Box::new(harust_framework::cache::memory::InMemoryCache::new());
    cache_manager.extend("memory", memory_driver);
    
    // Add Redis Cache Driver
    let redis_driver = Box::new(harust_framework::cache::redis::RedisCacheDriver::new(redis_manager.clone(), "harust_cache"));
    cache_manager.extend("redis", redis_driver);
    cache_manager.default = "redis".to_string(); // Use Redis as default!

    let cache = std::sync::Arc::new(cache_manager);

    // 2.9 Mailer Setup
    let mut mail_manager = harust_framework::mail::MailManager::new("log");
    let log_driver = Box::new(harust_framework::mail::log::LogDriver::new());
    mail_manager.extend("log", log_driver);
    
    // Uncomment this to use SMTP in production:
    // if let Ok(smtp_driver) = harust_framework::mail::smtp::SmtpDriver::new(&config) {
    //     mail_manager.extend("smtp", Box::new(smtp_driver));
    //     mail_manager = harust_framework::mail::MailManager::new("smtp"); // Change default
    // }
    
    let mail = std::sync::Arc::new(mail_manager);

    // 2.10 HTTP Client Setup
    let http_client = std::sync::Arc::new(harust_framework::http_client::HttpClient::new());

    // 2.11 Event Dispatcher Setup
    let event_manager = harust_framework::event::EventManager::new();
    
    // Setup Dummy Event Listener
    struct UserRegistered { pub email: String }
    struct SendWelcomeEmailListener;
    #[async_trait::async_trait]
    impl harust_framework::event::Listener for SendWelcomeEmailListener {
        async fn handle(&self, event: &(dyn std::any::Any + Send + Sync), _state: std::sync::Arc<AppState>) -> Result<(), harust_framework::exceptions::AppError> {
            if let Some(user_registered) = event.downcast_ref::<UserRegistered>() {
                tracing::info!("EVENT TRIGGERED: Mengirim email selamat datang ke {}", user_registered.email);
            }
            Ok(())
        }
    }
    event_manager.listen::<UserRegistered, _>(SendWelcomeEmailListener).await;
    
    let events = std::sync::Arc::new(event_manager);

    // 3.4 Initialize View Engine (Tera)
    let mut view = harust_framework::view::ViewManager::new("resources/views/**/*");
    
    // Register terjemahan kustom untuk Tera: {{ t(key="...", locale="id") }}
    view.register_function("t", |args: &std::collections::HashMap<String, tera::Value>| -> Result<tera::Value, tera::Error> {
        let key = args.get("key").and_then(|v: &tera::Value| v.as_str()).unwrap_or("");
        let locale = args.get("locale").and_then(|v: &tera::Value| v.as_str()).unwrap_or("en");
        
        let translated = rust_i18n::t!(key, locale = locale);
        Ok(tera::Value::String(translated.into()))
    });
    
    // Register helper Vite: {{ vite(path="resources/css/app.css") }}
    view.register_function("vite", |args: &std::collections::HashMap<String, tera::Value>| -> Result<tera::Value, tera::Error> {
        let path = args.get("path").and_then(|v: &tera::Value| v.as_str()).unwrap_or("");
        let env = std::env::var("APP_ENV").unwrap_or_else(|_| "local".to_string());
        
        let html = if env == "local" {
            // Dev Server Vite
            let ext = path.split('.').last().unwrap_or("");
            let base = format!(
                r#"<script type="module" src="http://localhost:5173/@vite/client"></script>"#
            );
            if ext == "css" {
                format!(r#"{}<link rel="stylesheet" href="http://localhost:5173/{}">"#, base, path)
            } else {
                format!(r#"{}<script type="module" src="http://localhost:5173/{}"></script>"#, base, path)
            }
        } else {
            // Produksi: Harusnya baca public/build/.vite/manifest.json
            // Untuk simulasi ini kita langsung tunjuk ke build path
            let filename = path.split('/').last().unwrap_or("");
            let ext = path.split('.').last().unwrap_or("");
            if ext == "css" {
                format!(r#"<link rel="stylesheet" href="/build/assets/{}">"#, filename)
            } else {
                format!(r#"<script type="module" src="/build/assets/{}"></script>"#, filename)
            }
        };
        
        Ok(tera::Value::String(html))
    });
    
    let view = std::sync::Arc::new(view);

    // 3.4.5 Initialize Broadcast Manager (WebSockets)
    let broadcaster = std::sync::Arc::new(harust_framework::broadcaster::BroadcastManager::new());
    
    // Telescope Manager (menyimpan log hingga 100 entries di memory)
    let telescope = std::sync::Arc::new(harust_framework::telescope::TelescopeManager::new(100));

    // 3. Dependency Injection Container (AppState)
    let app_state = AppState {
        db: std::sync::Arc::new(db_conn),
        config: std::sync::Arc::new(config),
        storage: std::sync::Arc::new(storage),
        queue: queue.clone(),
        cache: cache.clone(),
        mail: mail.clone(),
        http: http_client.clone(),
        events: events.clone(),
        view: view.clone(),
        broadcaster: broadcaster.clone(),
        telescope: telescope.clone(),
        redis: Some(redis_manager.clone()),
    };

    // 3.5 Start Background Queue Worker
    harust_framework::queue::QueueManager::start_worker(queue.clone(), std::sync::Arc::new(app_state.clone()));

    // 3.6 Task Scheduler (Cron Jobs)
    let mut scheduler = harust_framework::scheduler::SchedulerManager::new().await.expect("Gagal inisialisasi Scheduler");
    scheduler.add_job("1/30 * * * * *", || async {
        tracing::info!("🕒 [Cron Job] Berjalan setiap 30 detik: Membersihkan antrean lama...");
    }).await.expect("Gagal menambahkan job");
    scheduler.start().await.expect("Gagal memulai scheduler");

    // --- GLOBAL SECURITY MIDDLEWARE ---

    let cors_layer = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let rate_limit_layer = ConcurrencyLimitLayer::new(app_state.config.throttle_limit as usize);

    // 3.8 Session Setup
    let session_store = harust_framework::redis::session::RedisSessionStore::new(
        redis_manager.clone(),
        "harust_session"
    );
    let session_layer = tower_sessions::SessionManagerLayer::new(session_store)
        .with_secure(false) // Set to true if using HTTPS
        .with_same_site(tower_sessions::cookie::SameSite::Lax);

    // 4. Register Routes
    let app = Router::new()
        .route("/", axum::routing::get(routes::api::welcome_page))
        .route("/harust/telescope", get(harust_framework::telescope::dashboard))
        // 4.3 Add Fallback (404)
        .fallback(axum::routing::any(|| async { (axum::http::StatusCode::NOT_FOUND, "Halaman Tidak Ditemukan") }))
        // Global Middlewares (Telescope, Security, dll)
        .layer(axum::middleware::from_fn_with_state(
            app_state.clone(),
            harust_framework::http::middleware::telescope_middleware::telescope_logger
        ))
        .layer(axum::middleware::from_fn(harust_framework::http::middleware::security_headers_middleware))
        .nest("/api", routes::api::routes(app_state.clone()))
        .layer(axum::middleware::from_fn(harust_framework::http::middleware::csrf_middleware))
        .layer(session_layer)
        .layer(cors_layer)
        .layer(rate_limit_layer)
        .layer(axum::middleware::from_fn_with_state(
            std::sync::Arc::new(app_state.clone()),
            harust_framework::http::middleware::global_error_handler
        ))
        .fallback_service(tower_http::services::ServeDir::new("public")) // 4.5 Static File Server
        .with_state(app_state);

    // 5. Run Kernel
    let addr = SocketAddr::from(([127, 0, 0, 1], 8000));
    tracing::info!("Harust Framework running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app.into_make_service())
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Gagal menginstal handler Ctrl+C");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Gagal menginstal handler signal")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    
    tracing::info!("🛑 Menerima sinyal terminasi. Memulai Graceful Shutdown...");
    tracing::info!("⏳ Menunggu semua HTTP Request dan Queue Job selesai diproses...");
}
