use deadpool_postgres::CreatePoolError;
use std::error::Error as StdError;
use std::fmt;
use std::num::ParseIntError;

type DynError = dyn StdError + Send + Sync + 'static;

// #[cfg_attr(test, derive(serde::Serialize))]
#[derive(Debug, serde::Serialize)]
pub struct ErrorMessage {
    message: String,
    details: Option<String>,
    #[serde(skip_serializing)]
    internal: Option<Box<DynError>>,
}

impl ErrorMessage {
    pub fn new(message: String, details: Option<String>) -> Self {
        ErrorMessage {
            message,
            details,
            internal: None,
        }
    }

    pub fn with_source(
        message: String,
        details: Option<String>,
        source: impl StdError + Send + Sync + 'static,
    ) -> Self {
        ErrorMessage {
            message,
            details,
            internal: Some(Box::new(source)),
        }
    }
}

impl fmt::Display for ErrorMessage {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)?;
        if let Some(ref details) = self.details {
            write!(f, ": {}", details)?;
        }
        Ok(())
    }
}

impl StdError for ErrorMessage {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        //self.internal.as_deref()
        self.internal.as_ref().map(|c| c.as_ref() as &dyn StdError)
    }
}

impl From<String> for ErrorMessage {
    fn from(message: String) -> Self {
        ErrorMessage::new(message, None)
    }
}

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub enum ConnectionError {
    InvalidPort(ErrorMessage),
    InvalidPool(ErrorMessage),
    InvalidConnection(ErrorMessage),
}

impl fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ConnectionError::InvalidPort(e) => write!(f, "{}", e),
            ConnectionError::InvalidPool(e) => write!(f, "{}", e),
            ConnectionError::InvalidConnection(e) => write!(f, "{}", e),
        }
    }
}

impl StdError for ConnectionError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            ConnectionError::InvalidPort(e) => e.source(),
            ConnectionError::InvalidPool(e) => e.source(),
            ConnectionError::InvalidConnection(e) => e.source(),
        }
    }
}

impl From<ParseIntError> for ConnectionError {
    fn from(err: ParseIntError) -> Self {
        let details = Some(ParseIntError::to_string(&err));
        let message = String::from("Invalid port number");
        let error = ErrorMessage::with_source(message, details, err);
        ConnectionError::InvalidPort(error)
    }
}

impl From<CreatePoolError> for ConnectionError {
    fn from(err: CreatePoolError) -> Self {
        let details = Some(CreatePoolError::to_string(&err));
        let message = String::from("Failed to create connection pool");
        let error = ErrorMessage::with_source(message, details, err);
        ConnectionError::InvalidPool(error)
    }
}

impl From<tokio_postgres::Error> for ConnectionError {
    fn from(err: tokio_postgres::Error) -> Self {
        let details = Some(err.to_string());
        let message = String::from("Failed to connect to database");
        let error = ErrorMessage::with_source(message, details, err);
        ConnectionError::InvalidConnection(error)
    }
}
