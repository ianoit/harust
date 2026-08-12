use async_trait::async_trait;
use crate::exceptions::AppError;
use std::collections::HashMap;

pub mod memory;
pub mod redis;

#[async_trait]
pub trait CacheDriver: Send + Sync {
    async fn get(&self, key: &str) -> Result<Option<String>, AppError>;
    async fn put(&self, key: &str, value: &str, ttl_secs: Option<u64>) -> Result<(), AppError>;
    async fn forget(&self, key: &str) -> Result<(), AppError>;
    async fn flush(&self) -> Result<(), AppError>;
}

pub struct CacheManager {
    drivers: HashMap<String, Box<dyn CacheDriver>>,
    pub default: String,
}

impl CacheManager {
    pub fn new() -> Self {
        Self {
            drivers: HashMap::new(),
            default: "memory".to_string(),
        }
    }

    pub fn extend(&mut self, name: &str, driver: Box<dyn CacheDriver>) {
        self.drivers.insert(name.to_string(), driver);
    }

    pub fn driver(&self, name: &str) -> Result<&dyn CacheDriver, AppError> {
        self.drivers.get(name)
            .map(|d| d.as_ref())
            .ok_or_else(|| AppError::InternalError(format!("Cache driver '{}' not found", name)))
    }

    pub async fn get(&self, key: &str) -> Result<Option<String>, AppError> {
        self.driver(&self.default)?.get(key).await
    }

    pub async fn put(&self, key: &str, value: &str, ttl_secs: Option<u64>) -> Result<(), AppError> {
        self.driver(&self.default)?.put(key, value, ttl_secs).await
    }

    pub async fn forget(&self, key: &str) -> Result<(), AppError> {
        self.driver(&self.default)?.forget(key).await
    }

    pub async fn flush(&self) -> Result<(), AppError> {
        self.driver(&self.default)?.flush().await
    }
}
