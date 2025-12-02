use crate::postgresql::{ClusterID, ConnectionData, CreatePoolError, Key};
use deadpool_postgres::{Config, Runtime};
use std::{collections::HashMap, str::FromStr, sync::Arc};
use tokio::sync::RwLock;

use tokio_postgres::NoTls;
use tracing::info;

pub struct DatabasePool {
    // Unique identifier for PostgreSQL cluster
    // All connections in the pool are associated
    // with one cluster
    pub cluster_id: ClusterID,
    pub dbname: String,
    // config which has been used to connect to the database
    config: Config,
    // Actual async pool of connections to PostgreSQL cluster
    pool: deadpool_postgres::Pool,
}

impl DatabasePool {
    pub async fn from(conn: ConnectionData) -> Result<Self, CreatePoolError> {
        DatabasePool::from_raw(
            conn.host,
            conn.port,
            conn.dbname,
            conn.user,
            conn.password,
            conn.options,
        )
        .await
    }

    pub async fn from_raw(
        host: Option<String>,
        port: Option<String>,
        dbname: Option<String>,
        user: Option<String>,
        password: Option<String>,
        options: Option<String>,
    ) -> Result<Self, CreatePoolError> {
        let port = port.map(|port| u16::from_str(&port)).transpose()?;

        let mut config = Config::new();
        config.host = host;
        config.port = port;
        config.dbname = dbname;
        config.user = user;
        config.password = password;
        config.options = options;
        config.application_name = Some("relladb".to_string());

        let pool = config.create_pool(Some(Runtime::Tokio1), NoTls)?;
        let client = pool.get().await?;

        let rows = client
            .query(
                "SELECT system_identifier as cluster_id FROM pg_control_system()",
                &[],
            )
            .await?;

        let id: i64 = rows[0].get("cluster_id");

        info!("system_identifier: {}", id);

        let rows = client
            .query("SELECT current_database() as name;", &[])
            .await?;

        let dbname: String = rows[0].get("dbname");

        info!("connected database name: {}", dbname);

        let cluster_id = ClusterID::new(id);
        let conn = DatabasePool {
            cluster_id,
            dbname,
            config,
            pool,
        };

        Ok(conn)
    }
}

pub type HMClusterPool = HashMap<Key, DatabasePool>;

#[derive(Clone)]
pub struct ClusterPool {
    hm: Arc<tokio::sync::RwLock<HMClusterPool>>,
}

impl ClusterPool {
    pub fn new() -> Self {
        let hm = HMClusterPool::new();
        let rwlock = tokio::sync::RwLock::new(hm);

        ClusterPool {
            hm: Arc::new(rwlock),
        }
    }

    pub async fn add_pool(&self, key: Key, dbpool: DatabasePool) {
        let mut hm = self.hm.write().await;
        hm.insert(key, dbpool);
    }
}
