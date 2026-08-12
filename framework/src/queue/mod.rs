use async_trait::async_trait;
use crate::exceptions::AppError;
use crate::state::AppState;
use std::sync::Arc;

pub mod memory;
pub mod redis;

#[typetag::serde(tag = "type")]
#[async_trait]
pub trait Job: Send + Sync + 'static {
    async fn handle(&self, state: Arc<AppState>) -> Result<(), AppError>;
}

#[async_trait]
pub trait QueueDriver: Send + Sync {
    async fn push(&self, queue: &str, job: Box<dyn Job>) -> Result<(), AppError>;
    async fn pop(&self, queue: &str) -> Result<Option<Box<dyn Job>>, AppError>;
}

pub struct QueueManager {
    driver: Box<dyn QueueDriver>,
    default_queue: String,
}

impl QueueManager {
    pub fn new(driver: Box<dyn QueueDriver>) -> Self {
        Self { 
            driver,
            default_queue: "default".to_string(),
        }
    }

    pub async fn dispatch(&self, job: Box<dyn Job>) -> Result<(), AppError> {
        self.driver.push(&self.default_queue, job).await
    }

    pub fn start_worker(queue_manager: Arc<Self>, state: Arc<AppState>) {
        tokio::spawn(async move {
            tracing::info!("Queue Worker started in background.");
            loop {
                match queue_manager.driver.pop(&queue_manager.default_queue).await {
                    Ok(Some(job)) => {
                        if let Err(e) = job.handle(state.clone()).await {
                            tracing::error!("Job failed during execution: {:?}", e);
                        }
                    }
                    Ok(None) => {
                        // Queue empty, wait a bit
                        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                    }
                    Err(e) => {
                        tracing::error!("Error pulling job from queue: {:?}", e);
                        tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
                    }
                }
            }
        });
    }
}
