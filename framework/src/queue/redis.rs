use async_trait::async_trait;
use crate::exceptions::AppError;
use crate::redis::RedisManager;
use super::{Job, QueueDriver};
use std::sync::Arc;
use redis::AsyncCommands;

pub struct RedisQueueDriver {
    manager: Arc<RedisManager>,
    prefix: String,
}

impl RedisQueueDriver {
    pub fn new(manager: Arc<RedisManager>, prefix: &str) -> Self {
        Self {
            manager,
            prefix: prefix.to_string(),
        }
    }
    
    fn key(&self, queue: &str) -> String {
        format!("{}:{}", self.prefix, queue)
    }
}

#[async_trait]
impl QueueDriver for RedisQueueDriver {
    async fn push(&self, queue: &str, job: Box<dyn Job>) -> Result<(), AppError> {
        let mut conn = self.manager.get_connection().await?;
        
        let json = serde_json::to_string(&job)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize job: {}", e)))?;
            
        conn.lpush::<_, _, ()>(self.key(queue), json).await
            .map_err(|e| AppError::InternalError(format!("Redis LPUSH error: {}", e)))?;
            
        Ok(())
    }

    async fn pop(&self, queue: &str) -> Result<Option<Box<dyn Job>>, AppError> {
        let mut conn = self.manager.get_connection().await?;
        
        // RPOP pops from the right, LPUSH pushes to the left. (FIFO)
        let result: Option<String> = conn.rpop(self.key(queue), None).await
            .map_err(|e| AppError::InternalError(format!("Redis RPOP error: {}", e)))?;
            
        if let Some(json) = result {
            let job: Box<dyn Job> = serde_json::from_str(&json)
                .map_err(|e| AppError::InternalError(format!("Failed to deserialize job: {}", e)))?;
            Ok(Some(job))
        } else {
            Ok(None)
        }
    }
}
