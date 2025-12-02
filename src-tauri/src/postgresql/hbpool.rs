use crate::postgresql::{ClusterID, CreatePoolError};
use deadpool_postgres::{
    Config as DeadPoolConfig, Manager, ManagerConfig, RecyclingMethod, Runtime,
};
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

use tokio_postgres::NoTls;
use tracing::info;

const POOL_SIZE: usize = 1;
const WAIT_TIMEOUT: Option<Duration> = Some(Duration::from_secs(10));
const RUNTIME: Runtime = Runtime::Tokio1;

pub struct HeartBeat {
    // Unique identifier for PostgreSQL cluster
    // All connections in the pool are associated
    // with one cluster
    pub cluster_id: ClusterID,
    // config which has been used to connect to the database
    config: DeadPoolConfig,
    // Actual async pool of connections to PostgreSQL cluster
    pool: deadpool_postgres::Pool,
}

impl HeartBeat {
    pub async fn from(
        host: Option<String>,
        port: Option<String>,
        dbname: Option<String>,
        user: Option<String>,
        password: Option<String>,
        options: Option<String>,
    ) -> Result<Self, CreatePoolError> {
        let port = port.map(|port| u16::from_str(&port)).transpose()?;

        let mut config = DeadPoolConfig::new();
        config.host = host;
        config.port = port;
        config.dbname = dbname;
        config.user = user;
        config.password = password;
        config.options = options;
        config.application_name = Some("relladb-heartbeat".to_string());

        let pg_config = config.get_pg_config()?;

        let manager_config = ManagerConfig {
            recycling_method: RecyclingMethod::Fast,
        };

        let manager = Manager::from_config(pg_config, NoTls, manager_config);

        let pool_builder = deadpool_postgres::Pool::builder(manager)
            .max_size(POOL_SIZE)
            .wait_timeout(WAIT_TIMEOUT)
            .runtime(RUNTIME);

        let pool = pool_builder.build()?;
        let client = pool.get().await?;

        let rows = client
            .query(
                "SELECT system_identifier as cluster_id FROM pg_control_system()",
                &[],
            )
            .await?;

        let id: i64 = rows[0].get("cluster_id");

        info!("create heart beat for cluster: {}", id);

        let cluster_id = ClusterID::new(id);
        let conn = HeartBeat {
            cluster_id,
            config,
            pool,
        };

        Ok(conn)
    }
}

#[derive(Clone)]
pub struct HeartBeatPool {
    pool: Arc<tokio::sync::RwLock<HashMap<ClusterID, HeartBeat>>>,
}

impl HeartBeatPool {
    pub fn new() -> Self {
        let hm = HashMap::new();
        let rwlock = tokio::sync::RwLock::new(hm);

        HeartBeatPool {
            pool: Arc::new(rwlock),
        }
    }

    pub async fn add_heartbeat(&self, cluster_id: ClusterID, heartbeat: HeartBeat) {
        let mut pool = self.pool.write().await;
        pool.insert(cluster_id, heartbeat);
    }
}
