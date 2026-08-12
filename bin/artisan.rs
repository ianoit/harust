use clap::Parser;
use harust_framework::cli::{Cli, Commands};
use sea_orm_migration::MigratorTrait;

#[path = "../database/mod.rs"]
mod database;
use database::migrations::Migrator;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    
    match &cli.command {
        Commands::Migrate => {
            dotenvy::dotenv().ok();
            let db = harust_framework::database::connect().await.expect("Failed to connect to DB");
            Migrator::up(&db.default, None).await.expect("Migration failed");
            println!("Migrations ran successfully!");
        }
        Commands::DbSeed => {
            dotenvy::dotenv().ok();
            let db = harust_framework::database::connect().await.expect("Failed to connect to DB");
            database::seeders::run_all(&db.default).await.expect("Seeder failed");
            println!("Database seeding completed successfully!");
        }
        Commands::Tinker => {
            dotenvy::dotenv().ok();
            
            // 1. Config
            let config = harust_framework::config::AppConfig::new();
            
            // 2. Redis
            let redis_url = std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_string());
            let redis_manager = harust_framework::redis::RedisManager::new(&redis_url).unwrap();
            let redis_manager = std::sync::Arc::new(redis_manager);

            // 3. Cache
            let mut cache_manager = harust_framework::cache::CacheManager::new();
            let redis_driver = Box::new(harust_framework::cache::redis::RedisCacheDriver::new(redis_manager.clone(), "harust_cache"));
            cache_manager.extend("redis", redis_driver);
            cache_manager.default = "redis".to_string();
            let cache = std::sync::Arc::new(cache_manager);

            // 4. Queue (using Memory for Tinker is fine, or Redis since we already have RedisManager)
            let queue_driver = Box::new(harust_framework::queue::redis::RedisQueueDriver::new(redis_manager.clone(), "harust_queue"));
            let queue_manager = harust_framework::queue::QueueManager::new(queue_driver);
            
            let app_state = harust_framework::state::AppState {
                db: std::sync::Arc::new(harust_framework::database::DatabaseManager {
                    default: harust_framework::database::connect().await.expect("DB failed").default,
                    connections: std::collections::HashMap::new(),
                }),
                config: std::sync::Arc::new(config),
                storage: std::sync::Arc::new(harust_framework::storage::StorageManager::new()),
                queue: std::sync::Arc::new(queue_manager),
                cache,
                mail: std::sync::Arc::new(harust_framework::mail::MailManager::new("log")),
                http: std::sync::Arc::new(harust_framework::http_client::HttpClient::new()),
                events: std::sync::Arc::new(harust_framework::event::EventManager::new()),
                view: std::sync::Arc::new(harust_framework::view::ViewManager::new("resources/views/**/*.html")),
                broadcaster: std::sync::Arc::new(harust_framework::broadcaster::BroadcastManager::new()),
                telescope: std::sync::Arc::new(harust_framework::telescope::TelescopeManager::new(10)),
                redis: Some(redis_manager),
            };
            
            harust_framework::cli::tinker::run(app_state).await;
        }
        _ => {
            // Delegate to framework core
            harust_framework::cli::handle_command(&cli);
        }
    }
}
