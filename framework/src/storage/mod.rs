use async_trait::async_trait;
use crate::exceptions::AppError;
use std::collections::HashMap;

pub mod local;
pub mod s3;

#[async_trait]
pub trait StorageDriver: Send + Sync {
    async fn put(&self, path: &str, contents: &[u8]) -> Result<(), AppError>;
    async fn get(&self, path: &str) -> Result<Vec<u8>, AppError>;
    async fn delete(&self, path: &str) -> Result<(), AppError>;
    async fn exists(&self, path: &str) -> Result<bool, AppError>;
}

pub struct StorageManager {
    drivers: HashMap<String, Box<dyn StorageDriver>>,
    default: String,
}

impl StorageManager {
    pub fn new() -> Self {
        Self {
            drivers: HashMap::new(),
            default: "local".to_string(),
        }
    }

    pub fn extend(&mut self, name: &str, driver: Box<dyn StorageDriver>) {
        self.drivers.insert(name.to_string(), driver);
    }

    pub fn disk(&self, name: &str) -> Result<&dyn StorageDriver, AppError> {
        self.drivers.get(name)
            .map(|d| d.as_ref())
            .ok_or_else(|| AppError::InternalError(format!("Storage disk '{}' not found", name)))
    }

    // Proxy methods to default driver
    pub async fn put(&self, path: &str, contents: &[u8]) -> Result<(), AppError> {
        self.disk(&self.default)?.put(path, contents).await
    }

    pub async fn get(&self, path: &str) -> Result<Vec<u8>, AppError> {
        self.disk(&self.default)?.get(path).await
    }

    pub async fn delete(&self, path: &str) -> Result<(), AppError> {
        self.disk(&self.default)?.delete(path).await
    }

    pub async fn exists(&self, path: &str) -> Result<bool, AppError> {
        self.disk(&self.default)?.exists(path).await
    }
}
