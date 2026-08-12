use super::CacheDriver;
use async_trait::async_trait;
use crate::exceptions::AppError;
use std::collections::HashMap;
use std::time::{Instant, Duration};
use tokio::sync::RwLock;

pub struct InMemoryCache {
    // Menyimpan data beserta batas waktu hidupnya (jika ada)
    store: RwLock<HashMap<String, (String, Option<Instant>)>>,
}

impl InMemoryCache {
    pub fn new() -> Self {
        Self {
            store: RwLock::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl CacheDriver for InMemoryCache {
    async fn get(&self, key: &str) -> Result<Option<String>, AppError> {
        let store = self.store.read().await;
        
        if let Some((value, expires_at)) = store.get(key) {
            // Periksa jika waktu sudah melampaui kedaluwarsa
            if let Some(exp) = expires_at {
                if Instant::now() > *exp {
                    // Daripada melakukan penghapusan dan memblokir rwlock,
                    // biarkan ia terhapus nanti atau kita anggap None
                    return Ok(None);
                }
            }
            return Ok(Some(value.clone()));
        }
        Ok(None)
    }

    async fn put(&self, key: &str, value: &str, ttl_secs: Option<u64>) -> Result<(), AppError> {
        let mut store = self.store.write().await;
        
        let expires_at = ttl_secs.map(|secs| Instant::now() + Duration::from_secs(secs));
        store.insert(key.to_string(), (value.to_string(), expires_at));
        
        Ok(())
    }

    async fn forget(&self, key: &str) -> Result<(), AppError> {
        let mut store = self.store.write().await;
        store.remove(key);
        Ok(())
    }

    async fn flush(&self) -> Result<(), AppError> {
        let mut store = self.store.write().await;
        store.clear();
        Ok(())
    }
}
