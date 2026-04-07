use async_trait::async_trait;
use lettre::{
    message::Mailbox, transport::smtp::authentication::Credentials, AsyncSmtpTransport,
    AsyncTransport, Message, Tokio1Executor,
};
use std::env;
use thiserror::Error;
use tracing::info;

#[derive(Debug, Error)]
pub enum MailerError {
    #[error("missing env var: {0}")]
    MissingEnv(String),
    #[error("invalid env var {name}: {message}")]
    InvalidEnv { name: String, message: String },
    #[error("failed to build email message: {0}")]
    Build(#[from] lettre::error::Error),
    #[error("failed to parse email address: {0}")]
    Address(#[from] lettre::address::AddressError),
    #[error("smtp transport error: {0}")]
    Smtp(#[from] lettre::transport::smtp::Error),
}

#[async_trait]
pub trait Mailer: Send + Sync {
    async fn send_verification_email(
        &self,
        recipient_email: &str,
        verification_url: &str,
    ) -> Result<(), MailerError>;
}

pub struct LogMailer;

impl LogMailer {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Mailer for LogMailer {
    async fn send_verification_email(
        &self,
        recipient_email: &str,
        verification_url: &str,
    ) -> Result<(), MailerError> {
        info!(
            recipient_email = recipient_email,
            verification_url = verification_url,
            "verification email (log mailer)"
        );
        Ok(())
    }
}

pub struct SmtpMailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from_email: String,
    from_name: String,
}

impl SmtpMailer {
    pub fn from_env() -> Result<Self, MailerError> {
        let host = required_env("SMTP_HOST")?;
        let port = optional_env_u16("SMTP_PORT", 587)?;
        let username = required_env("SMTP_USERNAME")?;
        let password = required_env("SMTP_PASSWORD")?;
        let from_email = required_env("SMTP_FROM_EMAIL")?;
        let from_name = env::var("SMTP_FROM_NAME").unwrap_or_else(|_| "Rellabs".to_string());

        let credentials = Credentials::new(username, password);

        let transport = AsyncSmtpTransport::<Tokio1Executor>::relay(&host)?
            .port(port)
            .credentials(credentials)
            .build();

        Ok(Self {
            transport,
            from_email,
            from_name,
        })
    }
}

#[async_trait]
impl Mailer for SmtpMailer {
    async fn send_verification_email(
        &self,
        recipient_email: &str,
        verification_url: &str,
    ) -> Result<(), MailerError> {
        let from: Mailbox = format!("{} <{}>", self.from_name, self.from_email).parse()?;
        let to: Mailbox = recipient_email.parse()?;

        let body = format!(
            "Подтвердите адрес электронной почты.\n\n\
             Перейдите по ссылке:\n\
             {verification_url}\n\n\
             Если вы не создавали аккаунт, просто проигнорируйте это письмо."
        );

        let message = Message::builder()
            .from(from)
            .to(to)
            .subject("Подтверждение адреса электронной почты")
            .body(body)?;

        self.transport.send(message).await?;

        Ok(())
    }
}

fn required_env(name: &str) -> Result<String, MailerError> {
    env::var(name).map_err(|_| MailerError::MissingEnv(name.to_string()))
}

fn optional_env_u16(name: &str, default: u16) -> Result<u16, MailerError> {
    match env::var(name) {
        Ok(raw) => raw.parse::<u16>().map_err(|_| MailerError::InvalidEnv {
            name: name.to_string(),
            message: "expected u16".to_string(),
        }),
        Err(_) => Ok(default),
    }
}
