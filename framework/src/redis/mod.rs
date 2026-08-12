use deadpool_redis::{Config, Pool, Runtime};
use crate::exceptions::AppError;

pub mod session;

#[derive(Clone, Debug)]
pub struct RedisManager {
    pub pool: Pool,
}

impl RedisManager {
    pub fn new(redis_url: &str) -> Result<Self, AppError> {
        let cfg = Config::from_url(redis_url);
        let pool = cfg.create_pool(Some(Runtime::Tokio1))
            .map_err(|e| AppError::InternalError(format!("Failed to create Redis pool: {}", e)))?;
        
        Ok(Self { pool })
    }

    pub async fn get_connection(&self) -> Result<deadpool_redis::Connection, AppError> {
        self.pool.get().await
            .map_err(|e| AppError::InternalError(format!("Failed to get Redis connection: {}", e)))
    }
}
