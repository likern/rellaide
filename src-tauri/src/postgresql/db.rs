use crate::postgresql::{ClusterPool, HeartBeatPool};

#[derive(Clone)]
pub struct PostgreSQL {
    // pub state: Arc<tokio::sync::Mutex<State>>,
    pub pool: ClusterPool,
    pub heartbeat: HeartBeatPool,
}

impl PostgreSQL {
    pub fn new() -> Self {
        let cluster_pool = ClusterPool::new();
        let hbpool = HeartBeatPool::new();

        Self {
            pool: cluster_pool,
            heartbeat: hbpool,
        }
    }
}
