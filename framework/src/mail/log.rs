use super::MailDriver;
use async_trait::async_trait;
use crate::exceptions::AppError;

pub struct LogDriver;

impl LogDriver {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl MailDriver for LogDriver {
    async fn send(&self, to: &str, subject: &str, body_html: &str) -> Result<(), AppError> {
        let divider = "==================================================";
        tracing::info!("\n{}\n[LogDriver] MOCK EMAIL SENT\nTo: {}\nSubject: {}\nBody:\n{}\n{}", divider, to, subject, body_html, divider);
        Ok(())
    }
}
