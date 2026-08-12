use async_trait::async_trait;
use crate::exceptions::AppError;
use std::collections::HashMap;

pub mod log;
pub mod smtp;

#[async_trait]
pub trait MailDriver: Send + Sync {
    async fn send(&self, to: &str, subject: &str, body_html: &str) -> Result<(), AppError>;
}

pub struct MailManager {
    drivers: HashMap<String, Box<dyn MailDriver>>,
    default: String,
}

impl MailManager {
    pub fn new(default_driver: &str) -> Self {
        Self {
            drivers: HashMap::new(),
            default: default_driver.to_string(),
        }
    }

    pub fn extend(&mut self, name: &str, driver: Box<dyn MailDriver>) {
        self.drivers.insert(name.to_string(), driver);
    }

    pub fn driver(&self, name: &str) -> Result<&dyn MailDriver, AppError> {
        self.drivers.get(name)
            .map(|d| d.as_ref())
            .ok_or_else(|| AppError::InternalError(format!("Mail driver '{}' not found", name)))
    }

    pub async fn send(&self, to: &str, subject: &str, body_html: &str) -> Result<(), AppError> {
        self.driver(&self.default)?.send(to, subject, body_html).await
    }
}
