use super::CacheDriver;
use crate::exceptions::AppError;
use crate::redis::RedisManager;
use async_trait::async_trait;
use redis::AsyncCommands;
use std::sync::Arc;

pub struct RedisCacheDriver {
    pub manager: Arc<RedisManager>,
    pub prefix: String,
}

impl RedisCacheDriver {
    pub fn new(manager: Arc<RedisManager>, prefix: &str) -> Self {
        Self {
            manager,
            prefix: prefix.to_string(),
        }
    }
    
    fn key(&self, k: &str) -> String {
        format!("{}:{}", self.prefix, k)
    }
}

#[async_trait]
impl CacheDriver for RedisCacheDriver {
    async fn get(&self, key: &str) -> Result<Option<String>, AppError> {
        let mut conn = self.manager.get_connection().await?;
        let result: Option<String> = conn.get(self.key(key)).await
            .map_err(|e| AppError::InternalError(format!("Redis get error: {}", e)))?;
        Ok(result)
    }

    async fn put(&self, key: &str, value: &str, ttl_seconds: Option<u64>) -> Result<(), AppError> {
        let mut conn = self.manager.get_connection().await?;
        if let Some(ttl) = ttl_seconds {
            conn.set_ex::<_, _, ()>(self.key(key), value, ttl).await
                .map_err(|e| AppError::InternalError(format!("Redis set_ex error: {}", e)))?;
        } else {
            conn.set::<_, _, ()>(self.key(key), value).await
                .map_err(|e| AppError::InternalError(format!("Redis set error: {}", e)))?;
        }
        Ok(())
    }

    async fn forget(&self, key: &str) -> Result<(), AppError> {
        let mut conn = self.manager.get_connection().await?;
        conn.del::<_, ()>(self.key(key)).await
            .map_err(|e| AppError::InternalError(format!("Redis del error: {}", e)))?;
        Ok(())
    }

    async fn flush(&self) -> Result<(), AppError> {
        // Warning: flushdb will delete all keys in the current db.
        let mut conn = self.manager.get_connection().await?;
        redis::cmd("FLUSHDB").query_async::<_, ()>(&mut conn).await
            .map_err(|e| AppError::InternalError(format!("Redis flushdb error: {}", e)))?;
        Ok(())
    }
}
