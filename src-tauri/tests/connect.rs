use app_lib::postgresql::{CreatePoolError, HeartBeat, HeartBeatPool};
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

#[tokio::test]
#[test_log::test]
async fn test_heart_beat_to_localhost() -> Result<(), CreatePoolError> {
    // info!(test_id = "postgres_001", "Starting connection test");
    // Если команда async, используйте tokio::spawn или await
    // debug!(test_id = "postgres_001", "Starting connection test");

    let heart_beat = HeartBeat::from(
        Some(String::from("localhost")),
        Some(String::from("5432")),
        Some(String::from("test")),
        Some(String::from("vm")),
        None,
        None,
    )
    .await?;
    let heart_beat_pool = HeartBeatPool::new();
    let cluster_id = heart_beat.cluster_id;
    heart_beat_pool.add_heartbeat(cluster_id, heart_beat).await;
    //let t = HeartBeatPool;
    // debug!(test_id = "postgres_001", "Finishing connection test");

    // let err = std::io::Error::new(std::io::ErrorKind::Other, "Example error");
    // error!(error = %err, module = "main", "Handled error");

    // if let Err(err) = result {
    //     // tracing::info!("connection error!!!!!!!");
    //     error!("[ERROR]: {}", err);
    //     return Err(err);
    // }
    Ok(())
}
