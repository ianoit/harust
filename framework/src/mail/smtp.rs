use super::MailDriver;
use async_trait::async_trait;
use crate::exceptions::AppError;
use crate::config::AppConfig;
use lettre::{AsyncTransport, AsyncSmtpTransport, Tokio1Executor, Message};
use lettre::transport::smtp::authentication::Credentials;
use lettre::message::{header::ContentType, Mailbox};
use std::str::FromStr;

pub struct SmtpDriver {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from_address: Mailbox,
}

impl SmtpDriver {
    pub fn new(config: &AppConfig) -> Result<Self, String> {
        let mut builder = if config.mail_port == 465 {
            AsyncSmtpTransport::<Tokio1Executor>::relay(&config.mail_host)
                .map_err(|e| e.to_string())?
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.mail_host)
                .port(config.mail_port)
        };

        if let (Some(user), Some(pass)) = (&config.mail_username, &config.mail_password) {
            let creds = Credentials::new(user.to_string(), pass.to_string());
            builder = builder.credentials(creds);
        }

        let from_address = Mailbox::from_str(&config.mail_from_address)
            .unwrap_or_else(|_| Mailbox::new(None, "hello@harust.local".parse().unwrap()));

        Ok(Self {
            transport: builder.build(),
            from_address,
        })
    }
}

#[async_trait]
impl MailDriver for SmtpDriver {
    async fn send(&self, to: &str, subject: &str, body_html: &str) -> Result<(), AppError> {
        let to_mailbox = Mailbox::from_str(to).map_err(|_| {
            AppError::InternalError(format!("Format email penerima tidak valid: {}", to))
        })?;

        let email = Message::builder()
            .from(self.from_address.clone())
            .to(to_mailbox)
            .subject(subject)
            .header(ContentType::TEXT_HTML)
            .body(body_html.to_string())
            .map_err(|e| AppError::InternalError(format!("Gagal membangun email: {}", e)))?;

        self.transport.send(email).await.map_err(|e| {
            AppError::InternalError(format!("Gagal mengirim email SMTP: {}", e))
        })?;

        Ok(())
    }
}
