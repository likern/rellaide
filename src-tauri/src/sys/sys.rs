use crate::sys::{error::FetchError, FetchKind};
use whoami;

pub struct LocalSystem {
    username: String,
    hostname: String,
}

impl LocalSystem {
    // pub fn new(username: String, hostname: String) -> Self {
    //     LocalSystem { username, hostname }
    // }

    pub async fn fetch() -> Result<Self, FetchError> {
        let handle = tokio::task::spawn_blocking(|| {
            let message = String::from("Failed to fetch username");
            let username = whoami::fallible::username()
                .map_err(|err| FetchError::new(FetchKind::Username, message))?;

            let message = String::from("Failed to fetch hostname");
            let hostname = whoami::fallible::hostname()
                .map_err(|err| FetchError::new(FetchKind::Hostname, message))?;

            let locsys = LocalSystem { username, hostname };
            Ok(locsys)
        })
        .await?;

        handle
    }
}
