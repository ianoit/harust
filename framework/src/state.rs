use crate::database::DatabaseManager;
use std::sync::Arc;
use crate::config::AppConfig;
use crate::storage::StorageManager;
use crate::queue::QueueManager;
use crate::cache::CacheManager;
use crate::mail::MailManager;
use crate::http_client::HttpClient;
use crate::event::EventManager;
use crate::view::ViewManager;
use crate::broadcaster::BroadcastManager;
use crate::telescope::TelescopeManager;
use crate::redis::RedisManager;

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<DatabaseManager>,
    pub config: Arc<AppConfig>,
    pub storage: Arc<StorageManager>,
    pub queue: Arc<QueueManager>,
    pub cache: Arc<CacheManager>,
    pub mail: Arc<MailManager>,
    pub http: Arc<HttpClient>,
    pub events: Arc<EventManager>,
    pub view: Arc<ViewManager>,
    pub broadcaster: Arc<BroadcastManager>,
    pub telescope: Arc<TelescopeManager>,
    pub redis: Option<Arc<RedisManager>>,
}
