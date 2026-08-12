use async_trait::async_trait;
use std::sync::Arc;
use crate::state::AppState;
use tokio::time::{interval, Duration};

#[async_trait]
pub trait Task: Send + Sync + 'static {
    async fn run(&self, state: Arc<AppState>);
}

pub struct ScheduledTask {
    interval_secs: u64,
    task: Box<dyn Task>,
}

pub struct ScheduleManager {
    tasks: Vec<ScheduledTask>,
}

impl ScheduleManager {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn every(&mut self, seconds: u64, task: Box<dyn Task>) {
        self.tasks.push(ScheduledTask {
            interval_secs: seconds,
            task,
        });
    }

    pub fn every_minute(&mut self, task: Box<dyn Task>) {
        self.every(60, task);
    }

    pub fn every_hour(&mut self, task: Box<dyn Task>) {
        self.every(3600, task);
    }

    pub fn every_day(&mut self, task: Box<dyn Task>) {
        self.every(86400, task);
    }

    pub fn start(self, state: Arc<AppState>) {
        for scheduled_task in self.tasks {
            let state_clone = state.clone();
            tokio::spawn(async move {
                let mut ticker = interval(Duration::from_secs(scheduled_task.interval_secs));
                
                ticker.tick().await; 
                
                tracing::info!("Scheduled task registered for every {} seconds", scheduled_task.interval_secs);
                
                loop {
                    ticker.tick().await;
                    scheduled_task.task.run(state_clone.clone()).await;
                }
            });
        }
    }
}
