use std::{env, sync::Arc};

use deadpool_postgres::{Config as PgConfig, ManagerConfig, Pool, RecyclingMethod, Runtime};
use thiserror::Error;
use tokio_postgres::NoTls;

use crate::mail::mailer::{LogMailer, Mailer, MailerError, SmtpMailer};

#[derive(Clone)]
pub struct AppState {
    pub db_pool: Pool,
    pub mailer: Arc<dyn Mailer>,
    pub public_frontend_base_url: String,
    pub public_backend_base_url: String,
    pub verification_ttl_hours: i32,
    pub password_min_length: usize,
}

impl AppState {
    pub fn from_env() -> Result<Self, StateInitError> {
        let db_pool = create_db_pool()?;

        let public_frontend_base_url =
            required_env("PUBLIC_FRONTEND_BASE_URL").map_err(StateInitError::MissingEnv)?;

        let public_backend_base_url =
            required_env("PUBLIC_BACKEND_BASE_URL").map_err(StateInitError::MissingEnv)?;

        let verification_ttl_hours = optional_env_i32("VERIFICATION_TTL_HOURS", 24)?;
        let password_min_length = optional_env_usize("PASSWORD_MIN_LENGTH", 15)?;

        let mailer: Arc<dyn Mailer> = if env::var("SMTP_HOST").is_ok() {
            Arc::new(SmtpMailer::from_env()?)
        } else {
            Arc::new(LogMailer::new())
        };

        Ok(Self {
            db_pool,
            mailer,
            public_frontend_base_url,
            public_backend_base_url,
            verification_ttl_hours,
            password_min_length,
        })
    }
}

#[derive(Debug, Error)]
pub enum StateInitError {
    #[error("missing env var: {0}")]
    MissingEnv(String),
    #[error("invalid env var {name}: {message}")]
    InvalidEnv { name: String, message: String },
    #[error("failed to create postgres pool: {0}")]
    Pool(#[from] deadpool_postgres::CreatePoolError),
    #[error("failed to initialize mailer: {0}")]
    Mailer(#[from] MailerError),
}

fn create_db_pool() -> Result<Pool, StateInitError> {
    let mut cfg = PgConfig::new();

    cfg.host = Some(required_env("PGHOST").map_err(StateInitError::MissingEnv)?);
    cfg.port = Some(optional_env_u16("PGPORT", 5432)?);
    cfg.user = Some(required_env("PGUSER").map_err(StateInitError::MissingEnv)?);
    cfg.password = Some(required_env("PGPASSWORD").map_err(StateInitError::MissingEnv)?);
    cfg.dbname = Some(required_env("PGDATABASE").map_err(StateInitError::MissingEnv)?);

    cfg.manager = Some(ManagerConfig {
        recycling_method: RecyclingMethod::Fast,
    });

    cfg.create_pool(Some(Runtime::Tokio1), NoTls)
        .map_err(StateInitError::Pool)
}

fn required_env(name: &str) -> Result<String, String> {
    env::var(name).map_err(|_| name.to_string())
}

fn optional_env_u16(name: &str, default: u16) -> Result<u16, StateInitError> {
    match env::var(name) {
        Ok(raw) => raw.parse::<u16>().map_err(|_| StateInitError::InvalidEnv {
            name: name.to_string(),
            message: "expected u16".to_string(),
        }),
        Err(_) => Ok(default),
    }
}

fn optional_env_i32(name: &str, default: i32) -> Result<i32, StateInitError> {
    match env::var(name) {
        Ok(raw) => raw.parse::<i32>().map_err(|_| StateInitError::InvalidEnv {
            name: name.to_string(),
            message: "expected i32".to_string(),
        }),
        Err(_) => Ok(default),
    }
}

fn optional_env_usize(name: &str, default: usize) -> Result<usize, StateInitError> {
    match env::var(name) {
        Ok(raw) => raw
            .parse::<usize>()
            .map_err(|_| StateInitError::InvalidEnv {
                name: name.to_string(),
                message: "expected usize".to_string(),
            }),
        Err(_) => Ok(default),
    }
}
