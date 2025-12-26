use crate::postgresql::{
    ConnectionData, CreatePoolError, HeartBeatError, HeartBeatPoolError, HeartBeatPoolStatus,
};

// #[derive(Debug, serde::Serialize)]
#[taurpc::ipc_type]
#[derive(Debug)]
pub struct DBError {
    pub message: String,
    pub details: Option<String>,
}

#[taurpc::ipc_type]
#[derive(Debug)]
pub struct DBSuccess {
    pub state: HeartBeatPoolStatus,
}

impl From<HeartBeatPoolStatus> for DBSuccess {
    fn from(status: HeartBeatPoolStatus) -> Self {
        DBSuccess { state: status }
    }
}

impl From<CreatePoolError> for DBError {
    fn from(err: CreatePoolError) -> Self {
        DBError {
            message: "Failed to create database pool".to_string(),
            details: Some(err.to_string()),
        }
    }
}

impl From<HeartBeatError> for DBError {
    fn from(err: HeartBeatError) -> Self {
        DBError {
            message: "Failed to create one heart beat for database".to_string(),
            details: Some(err.to_string()),
        }
    }
}

impl From<HeartBeatPoolError> for DBError {
    fn from(err: HeartBeatPoolError) -> Self {
        DBError {
            message: "Failed to create heart beat pool".to_string(),
            details: Some(err.to_string()),
        }
    }
}

#[taurpc::procedures(export_to = "../../src/api/api.ts")]
pub trait DatabaseAPI {
    async fn connect(conn: ConnectionData) -> Result<DBSuccess, DBError>;
}
