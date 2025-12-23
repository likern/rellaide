use std::time::Duration;

use app_lib::{
    db::{DBError, DatabaseAPI},
    postgresql::{ConnectionData, CreatePoolError, HeartBeat, HeartBeatPool, PostgreSQL},
};
use tokio_postgres::error::DbError;
use tracing::{debug, error, info};

// #[tokio::test]
// #[test_log::test]
// async fn test_connnect_to_localhost() -> Result<(), CreatePoolError> {
//     // info!(test_id = "postgres_001", "Starting connection test");
//     // Если команда async, используйте tokio::spawn или await
//     // debug!(test_id = "postgres_001", "Starting connection test");
//     let result = Connection::new(
//         Some(String::from("localhost")),
//         Some(String::from("5432")),
//         Some(String::from("test")),
//         Some(String::from("vm")),
//         None,
//         None,
//     )
//     .await;
//     // debug!(test_id = "postgres_001", "Finishing connection test");

//     // let err = std::io::Error::new(std::io::ErrorKind::Other, "Example error");
//     // error!(error = %err, module = "main", "Handled error");

//     if let Err(err) = result {
//         // tracing::info!("connection error!!!!!!!");
//         error!("[ERROR]: {}", err);
//         return Err(err);
//     }
//     Ok(())
// }

// At the end of the test we should see
// eleven heartbeats at log
#[tokio::test]
#[test_log::test]
async fn test_heart_beat_to_localhost() -> Result<(), DBError> {
    // info!(test_id = "postgres_001", "Starting connection test");
    // Если команда async, используйте tokio::spawn или await
    // debug!(test_id = "postgres_001", "Starting connection test");
    tokio::time::pause();

    let duration = Duration::from_secs(1);
    let pg = PostgreSQL::new(Some(duration));
    let conn = ConnectionData {
        host: Some(String::from("localhost")),
        port: Some(String::from("5432")),
        dbname: Some(String::from("test")),
        user: Some(String::from("vm")),
        password: None,
        options: None,
    };

    let pg = pg.connect(conn).await?;

    for _ in 0..10 {
        tokio::task::yield_now().await;
    }

    for _ in 0..11 {
        tokio::time::advance(duration).await;
        // tokio::task::yield_now().await;

        for _ in 0..5 {
            tokio::task::yield_now().await;
        }
    }

    for _ in 0..100 {
        tokio::task::yield_now().await;
    }

    Ok(())
}
