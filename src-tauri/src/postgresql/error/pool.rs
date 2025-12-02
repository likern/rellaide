use crate::postgresql::Error as PostgresError;
use deadpool_postgres::CreatePoolError as DeadpoolCreatePoolError;
use deadpool_postgres::PoolError as DeadpoolPoolError;
use std::error::Error as StdError;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, serde::Serialize)]
pub enum CreatePoolError {
    InvalidPort(PostgresError),
    InvalidPool(PostgresError),
    InvalidConnection(PostgresError),
}

impl fmt::Display for CreatePoolError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CreatePoolError::InvalidPort(e) => write!(f, "{}", e),
            CreatePoolError::InvalidPool(e) => write!(f, "{}", e),
            CreatePoolError::InvalidConnection(e) => write!(f, "{}", e),
        }
    }
}

impl StdError for CreatePoolError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            CreatePoolError::InvalidPort(e) => e.source(),
            CreatePoolError::InvalidPool(e) => e.source(),
            CreatePoolError::InvalidConnection(e) => e.source(),
        }
    }
}

impl From<ParseIntError> for CreatePoolError {
    fn from(err: ParseIntError) -> Self {
        let details = Some(ParseIntError::to_string(&err));
        let message = String::from("Invalid port number");
        let error = PostgresError::with_source(message, details, err);
        CreatePoolError::InvalidPort(error)
    }
}

impl From<DeadpoolCreatePoolError> for CreatePoolError {
    fn from(err: DeadpoolCreatePoolError) -> Self {
        let details = Some(err.to_string());
        let message = String::from("Failed to create connection pool");
        let error = PostgresError::with_source(message, details, err);
        CreatePoolError::InvalidPool(error)
    }
}

impl From<DeadpoolPoolError> for CreatePoolError {
    fn from(err: DeadpoolPoolError) -> Self {
        let details = Some(err.to_string());
        let message = String::from("Failed to get connection (client) from connection pool");
        let error = PostgresError::with_source(message, details, err);
        CreatePoolError::InvalidPool(error)
    }
}

impl From<tokio_postgres::Error> for CreatePoolError {
    fn from(err: tokio_postgres::Error) -> Self {
        let details = Some(err.to_string());
        let message = String::from("Failed to connect to database");
        let error = PostgresError::with_source(message, details, err);
        CreatePoolError::InvalidConnection(error)
    }
}

impl From<deadpool_postgres::ConfigError> for CreatePoolError {
    fn from(err: deadpool_postgres::ConfigError) -> Self {
        let details = Some(err.to_string());
        let message = String::from("Failed to connect to database");
        let error = PostgresError::with_source(message, details, err);
        CreatePoolError::InvalidConnection(error)
    }
}

impl From<deadpool_postgres::BuildError> for CreatePoolError {
    fn from(err: deadpool_postgres::BuildError) -> Self {
        let details = Some(err.to_string());
        let message = String::from("Failed to connect to database");
        let error = PostgresError::with_source(message, details, err);
        CreatePoolError::InvalidConnection(error)
    }
}
