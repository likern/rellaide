use crate::postgresql::ServerStatus;
use crate::postgresql::{ClusterID, ConnectionData, CreatePoolError};
use deadpool_postgres::{
    Config as DeadPoolConfig, Manager, ManagerConfig, RecyclingMethod, Runtime,
};
use futures::future::join_all;
use serde::{Deserialize, Serialize};
use tokio::task::JoinHandle;

use std::collections::HashMap;
use std::fmt::{self, Display};
use std::str::FromStr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use futures::stream;
use futures::StreamExt;
use tokio::select;
use tokio::time::{interval, Interval};
use tokio_postgres::NoTls;
use tokio_stream::wrappers::IntervalStream;
use tracing::error;
use tracing::info;
use tracing::warn;

use deadpool_postgres::CreatePoolError as DeadpoolCreatePoolError;
use deadpool_postgres::PoolError as DeadpoolPoolError;

const POOL_SIZE: usize = 1;
const WAIT_TIMEOUT: Option<Duration> = Some(Duration::from_secs(10));
const RUNTIME: Runtime = Runtime::Tokio1;
const FOR_EACH_LIMIT: usize = 8;

#[derive(Debug)]
pub enum HeartBeatStatus {
    Healthy,
    Unhealthy,
    Cancelled,
    Timeout,
}

#[derive(Debug, serde::Serialize)]
pub enum HeartBeatError {
    CheckError(String),
    StartError(String),
    ConnectionError(String),
    InvalidPool(String),
    InvalidConnection(String),
    InternalError(String),
}

impl fmt::Display for HeartBeatError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self)
    }
}

impl From<DeadpoolPoolError> for HeartBeatError {
    fn from(err: DeadpoolPoolError) -> Self {
        let details = Some(err.to_string());
        let message = String::from("Failed to get connection (client) from connection pool");
        HeartBeatError::InvalidPool(message)
    }
}

impl From<tokio_postgres::Error> for HeartBeatError {
    fn from(err: tokio_postgres::Error) -> Self {
        let details = Some(err.to_string());
        let message = String::from("Failed to connect to database");
        HeartBeatError::InternalError(message)
    }
}

pub struct HeartBeat {
    // Unique identifier for PostgreSQL cluster
    // All connections in the pool are associated
    // with one cluster
    pub cluster_id: ClusterID,
    // config which has been used to connect to the database
    config: DeadPoolConfig,
    // Actual async pool of connections to PostgreSQL cluster
    pool: deadpool_postgres::Pool,
    cancel_token: Option<CancellationToken>,
}

impl HeartBeat {
    pub async fn check(&self) -> Result<HeartBeatStatus, HeartBeatError> {
        let token = match &self.cancel_token {
            Some(t) => t,
            None => {
                return Err(HeartBeatError::CheckError(
                    "No cancellation token found".to_string(),
                ))
            }
        };

        select! {
          _ = token.cancelled() => {
            Ok(HeartBeatStatus::Cancelled)
          }
          client = self.pool.get() => {
            let mut rows = client?.query("SELECT 1 AS col;", &[]).await?;
            info!("heart beat: {:?}", rows);
            let row = match rows.pop() {
                Some(row) => row,
                None => {
                  error!(
                      name = "check",
                      component = "heartbeat",
                      message = format!("unexpected return value from heart beat query: {:?}", rows)
                  );
                  return Err(HeartBeatError::CheckError("heart beat error".to_string()))
                }
            };

            // FIXME: Add more robust check

            //let id: i64 = rows[0].get("col");
            Ok(HeartBeatStatus::Healthy)
          }
        }
    }

    pub async fn from(conn: ConnectionData) -> Result<Self, CreatePoolError> {
        HeartBeat::from_raw(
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
            cancel_token: None,
        };

        Ok(conn)
    }

    pub fn set_cancel_token(&mut self, token: CancellationToken) {
        self.cancel_token = Some(token);
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, specta::Type)]
pub enum HeartBeatPoolStatus {
    Initialized,
    Started,
    Paused,
    Stopped,
}

#[derive(Debug, serde::Serialize)]
pub enum HeartBeatPoolError {
    NewError(String),
    StartError(String),
}

impl fmt::Display for HeartBeatPoolError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self)
    }
}

pub struct HeartBeatPool {
    pool: tokio::sync::RwLock<HashMap<ClusterID, HeartBeat>>,
    duration: Duration,
    // parent cancellation token
    cancel_token: CancellationToken,
    task_handle: Mutex<Option<JoinHandle<()>>>,
    // stream: IntervalStream,
}

impl HeartBeatPool {
    pub fn new(duration: Duration) -> Self {
        let hm = HashMap::new();
        let rwlock = tokio::sync::RwLock::new(hm);
        let cancel_token = CancellationToken::new();
        let task_handle = Mutex::new(None);

        // let interval = interval(duration);
        // let stream = IntervalStream::new(interval);

        HeartBeatPool {
            pool: rwlock,
            duration,
            cancel_token,
            task_handle, // stream,
        }
    }

    pub async fn run_one_check(
        self: Arc<Self>,
        heart_beat: &HeartBeat,
    ) -> ServerStatus<HeartBeatStatus, HeartBeatError> {
        let res = timeout(self.duration, async move {
            let res = heart_beat.check().await;
            res
        })
        .await;

        match res {
            Ok(val) => val,
            // Will check if the heartbeat is successful
            // at the next heartbeat
            Err(err) => {
                warn!(
                    name = "timeout",
                    component = "heartbeat",
                    message = format!("timeout for waiting heartbeat result"),
                    error = err.to_string()
                );

                ServerStatus::Ok(HeartBeatStatus::Timeout)
            }
        }
    }

    pub async fn start(self: Arc<Self>) -> Result<HeartBeatPoolStatus, HeartBeatPoolError> {
        let self_clone = self.clone();

        let task_handle = tokio::spawn(async move {
            let interval = interval(self_clone.duration);
            let stream = IntervalStream::new(interval);
            let res = stream.for_each(|instant| async {
                // let pool = self.pool.clone();
                let hm = self_clone.pool.read().await;
                let res = hm.values().map(async |heart_beat| heart_beat.check().await);
                let res = join_all(res.collect::<Vec<_>>()).await;
                res.iter().for_each(|r| match r {
                    Ok(status) => {
                        info!(
                            name = "heartbeat",
                            component = "heartbeat",
                            message = format!("heartbeat succeeded"),
                            status = format!("{:?}", status)
                        );
                    }
                    Err(err) => {
                        warn!(
                            name = "heartbeat",
                            component = "heartbeat",
                            message = format!("heartbeat failed"),
                        );
                    }
                });
                ()
            });
            res.await;
        });

        let mut mutex_guard = self
            .task_handle
            .lock()
            .inspect_err(|poison| {
                error!(
                    name = "mutex",
                    component = "heartbeat",
                    message = format!("error while acquiring mutex"),
                    error = poison.to_string()
                );
            })
            .unwrap();

        *mutex_guard = Some(task_handle);
        Ok(HeartBeatPoolStatus::Started)
    }

    pub async fn stop(self: Arc<Self>) {
        self.cancel_token.cancel()
    }

    // pub async fn schedule_heartbeat(&self) {
    //     let mut pool = self.pool.write().await;
    //     for (cluster_id, heartbeat) in pool.iter_mut() {
    //         heartbeat.schedule_heartbeat().await;
    //     }
    // }

    pub async fn add_heartbeat(self: Arc<Self>, cluster_id: ClusterID, mut heartbeat: HeartBeat) {
        let child_token = self.cancel_token.child_token();
        heartbeat.set_cancel_token(child_token);

        let mut pool = self.pool.write().await;
        pool.insert(cluster_id, heartbeat);
    }
}
