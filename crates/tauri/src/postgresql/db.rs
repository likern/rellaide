use std::{sync::Arc, time::Duration};

use crate::postgresql::{ClusterPool, HeartBeatPool};

#[derive(Clone)]
pub struct PostgreSQL {
    // pub state: Arc<tokio::sync::Mutex<State>>,
    pub pool: Arc<ClusterPool>,
    pub heartbeat: Arc<HeartBeatPool>,
}

impl PostgreSQL {
    pub fn new(heart_beat: Option<Duration>) -> Self {
        let postgres = Arc::new(ClusterPool::new());
        let duration = heart_beat.unwrap_or(Duration::from_secs(30));
        let heartbeat = Arc::new(HeartBeatPool::new(duration));

        Self {
            pool: postgres,
            heartbeat: heartbeat,
        }
    }
}
