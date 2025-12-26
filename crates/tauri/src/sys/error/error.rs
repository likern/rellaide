use std::error::Error as StdError;
use std::fmt;

type DynError = dyn StdError + Send + Sync + 'static;

#[derive(Debug, serde::Serialize)]
pub struct Error {
    message: String,
    details: Option<String>,
    #[serde(skip_serializing)]
    internal: Option<Box<DynError>>,
}

impl Error {
    pub fn new(message: String, details: Option<String>) -> Self {
        Error {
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
        Error {
            message,
            details,
            internal: Some(Box::new(source)),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)?;
        if let Some(ref details) = self.details {
            write!(f, ": {}", details)?;
        }
        Ok(())
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.internal.as_ref().map(|c| c.as_ref() as &dyn StdError)
    }
}

impl From<String> for Error {
    fn from(message: String) -> Self {
        Error::new(message, None)
    }
}
