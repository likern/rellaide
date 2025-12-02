use std::{error::Error, fmt};

use tokio::task::JoinError;

type DynError = dyn Error + Send + Sync + 'static;

#[derive(Debug, serde::Serialize)]
pub enum FetchKind {
    Username,
    Hostname,
    Internal,
}

#[derive(Debug, serde::Serialize)]
pub struct FetchError {
    kind: FetchKind,
    message: String,

    #[serde(skip_serializing)]
    internal: Option<Box<DynError>>,
}

impl FetchError {
    pub fn new(kind: FetchKind, message: String) -> Self {
        FetchError {
            kind,
            message,
            internal: None,
        }
    }

    pub fn with_source(
        kind: FetchKind,
        message: String,
        source: impl Error + Send + Sync + 'static,
    ) -> Self {
        FetchError {
            kind,
            message,
            internal: Some(Box::new(source)),
        }
    }
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.kind {
            FetchKind::Username => {
                write!(f, "cannot fetch username")
            }
            FetchKind::Hostname => {
                write!(f, "cannot fetch hostname")
            }
            FetchKind::Internal => {
                write!(f, "internal error")
            }
        }
    }
}

impl From<JoinError> for FetchError {
    fn from(err: JoinError) -> Self {
        let message = String::from("cannot join task");
        let error = FetchError::with_source(FetchKind::Internal, message, err);
        error
    }
}

// impl From<DeadpoolCreatePoolError> for CreatePoolError {
//     fn from(err: DeadpoolCreatePoolError) -> Self {
//         let details = Some(err.to_string());
//         let message = String::from("Failed to create connection pool");
//         let error = PostgresError::with_source(message, details, err);
//         CreatePoolError::InvalidPool(error)
//     }
// }

// impl From<DeadpoolPoolError> for CreatePoolError {
//     fn from(err: DeadpoolPoolError) -> Self {
//         let details = Some(err.to_string());
//         let message = String::from("Failed to get connection (client) from connection pool");
//         let error = PostgresError::with_source(message, details, err);
//         CreatePoolError::InvalidPool(error)
//     }
// }

// impl From<tokio_postgres::Error> for CreatePoolError {
//     fn from(err: tokio_postgres::Error) -> Self {
//         let details = Some(err.to_string());
//         let message = String::from("Failed to connect to database");
//         let error = PostgresError::with_source(message, details, err);
//         CreatePoolError::InvalidConnection(error)
//     }
// }

// impl From<deadpool_postgres::ConfigError> for CreatePoolError {
//     fn from(err: deadpool_postgres::ConfigError) -> Self {
//         let details = Some(err.to_string());
//         let message = String::from("Failed to connect to database");
//         let error = PostgresError::with_source(message, details, err);
//         CreatePoolError::InvalidConnection(error)
//     }
// }

// impl From<deadpool_postgres::BuildError> for CreatePoolError {
//     fn from(err: deadpool_postgres::BuildError) -> Self {
//         let details = Some(err.to_string());
//         let message = String::from("Failed to connect to database");
//         let error = PostgresError::with_source(message, details, err);
//         CreatePoolError::InvalidConnection(error)
//     }
// }
