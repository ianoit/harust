use async_trait::async_trait;
use crate::exceptions::AppError;
use super::{Job, QueueDriver};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct MemoryQueueDriver {
    queues: Arc<RwLock<HashMap<String, Vec<Box<dyn Job>>>>>,
}

impl MemoryQueueDriver {
    pub fn new() -> Self {
        Self {
            queues: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

#[async_trait]
impl QueueDriver for MemoryQueueDriver {
    async fn push(&self, queue: &str, job: Box<dyn Job>) -> Result<(), AppError> {
        let mut queues = self.queues.write().await;
        let q = queues.entry(queue.to_string()).or_insert_with(Vec::new);
        q.push(job);
        Ok(())
    }

    async fn pop(&self, queue: &str) -> Result<Option<Box<dyn Job>>, AppError> {
        let mut queues = self.queues.write().await;
        if let Some(q) = queues.get_mut(queue) {
            if !q.is_empty() {
                return Ok(Some(q.remove(0)));
            }
        }
        Ok(None)
    }
}
