use crate::postgresql::{ConnectionData, CreatePoolError};

// #[derive(Debug, serde::Serialize)]
#[taurpc::ipc_type]
#[derive(Debug)]
pub struct DBError {
    pub message: String,
    pub details: Option<String>,
}

impl From<CreatePoolError> for DBError {
    fn from(err: CreatePoolError) -> Self {
        DBError {
            message: "Failed to create database pool".to_string(),
            details: Some(err.to_string()),
        }
    }
}

#[taurpc::procedures(export_to = "../src/api/api.ts")]
pub trait DatabaseAPI {
    async fn connect(conn: ConnectionData) -> Result<(), DBError>;
}
