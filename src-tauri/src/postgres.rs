//use deadpool_postgres::{Client, Manager, ManagerConfig, Pool, Runtime};
use crate::error::ConnectionError;
use postgres_types::Type;
use serde::{Deserialize, Serialize};
use serde_json::json;
use serde_json::{Map, Value as JsonValue};
use std::collections::HashMap;
use std::error::Error;
use std::fmt::format;
use std::num::ParseIntError;
use std::ops::Index;
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use taurpc::{procedures, resolvers};
use tokio_postgres::Error as PgError;
use tokio_postgres::{Client, Config, NoTls};
use tracing::error;
use tracing::info;

pub struct ClusterID {
    id: i64,
}

impl ClusterID {
    pub fn new(id: i64) -> ClusterID {
        ClusterID { id }
    }
}

pub struct Connection {
    cluster_id: ClusterID,
    // config which has been used to connect to the database
    config: Config,
    // actual established connection to the database
    client: Client,
}

impl Connection {
    pub async fn new(
        host: Option<String>,
        port: Option<String>,
        dbname: Option<String>,
        user: Option<String>,
        password: Option<String>,
        options: Option<String>,
    ) -> Result<Self, ConnectionError> {
        // let conn = format!("postgresql://{user}:{password}@{address}:{port}/{dbname}");
        // let conn = match param_list {
        //     Some(pl) => format!("{conn}?{pl}"),
        //     None => conn,
        // };

        let mut config = Config::new();

        host.inspect(|host| {
            config.host(host);
        });

        let port = port.map(|port| u16::from_str(&port)).transpose()?;
        port.inspect(|port| {
            config.port(*port);
        });

        dbname.inspect(|dbname| {
            config.dbname(dbname);
        });
        user.inspect(|user| {
            config.user(user);
        });
        password.inspect(|passwd| {
            config.password(passwd);
        });
        options.inspect(|options| {
            config.options(options);
        });

        let (client, connection) = config.connect(NoTls).await?;

        tokio::spawn(async move {
            if let Err(e) = connection.await {
                error!("connection error: {}", e);
            }
        });

        let rows = client
            .query(
                "SELECT system_identifier as cluster_id FROM pg_control_system()",
                &[],
            )
            .await?;
        let id: i64 = rows[0].get("cluster_id");
        //log::info!("system_identifier: {}", id);
        info!("system_identifier: {}", id);

        let cluster_id = ClusterID::new(id);
        let conn = Connection {
            cluster_id,
            config,
            client,
        };

        Ok(conn)
    }
}

pub struct RuntimeContext {
    connections: HashMap<ClusterID, Connection>,
    // Configuration for the database pool
    //pub config: Config,
    // Pool of connections for this database instance
    //pub pool: Pool,
    // All connection strings which were used for connecting
    // to this database
    // pub conn_strings: Vec<String>,
}

#[derive(Serialize, Deserialize, specta::Type, Debug, Clone)]
pub struct Account {
    account_id: i32,
    login: String,
    first_name: String,
    last_name: String,
}

#[procedures(export_to = "../src/api/api.ts")]
pub trait DatabaseAPI {
    async fn rella_get_nothing() -> Result<Vec<String>, String>;
    // async fn rella_get_accounts() -> Result<Vec<Account>, String>;
    // async fn save_conn_config(host: Option<String>, port: Option<String>, dbname: Option<String>, user: Option<String>, password: Option<String>, options: Option<String>) -> Result<String, Box<dyn Error>>;
    // async fn rella_pg_db_run_sql(query: String) -> Result<Vec<serde_json::Value>, String>;
}

#[derive(Clone)] // обязятельно Clone
pub struct PostgreSQL {
    // pub state: Arc<tokio::sync::Mutex<State>>,
}

#[resolvers]
impl DatabaseAPI for PostgreSQL {
    async fn rella_get_nothing(self) -> Result<Vec<String>, String> {
        Ok(vec!["Hello".to_string(), "World".to_string()])
    }

    // async fn save_conn_config(self, host: Option<String>, port: Option<String>, dbname: Option<String>, user: Option<String>, password: Option<String>, options: Option<String>) -> Result<String, DatabaseContextError> {
    //   let dbctx = DatabaseContext::from(host, port, dbname, user, password, options)?;
    //   let state = self.state.lock().await;

    //   let pg = Postgres::from(&conn_str).await.unwrap();
    //   let client: Client = pg.pool.unwrap().get().await.unwrap();

    //     let mut db = self.db.lock().await;

    //     db.conn_str = Some(conn_str.clone());

    //     // ← Этот способ работает ВО ВСЕХ версиях deadpool-postgres без исключений
    //     let pg_config = conn_str.parse::<PgConfig>().map_err(|e| e.to_string())?;

    //     let manager = Manager::new(pg_config, NoTls);

    //     let pool = Pool::builder(manager)
    //         .runtime(Runtime::Tokio1)
    //         .build()
    //         .map_err(|e| e.to_string())?;

    //     db.pool = Some(pool);

    //     Ok("connected".into())
    // }

    // async fn rella_pg_db_run_sql(self, query: String) -> Result<Vec<JsonValue>, String> {
    //     let pool = self
    //         .db
    //         .lock()
    //         .await
    //         .pool
    //         .as_ref()
    //         .ok_or("no connection")?
    //         .clone();

    //     let client: Client = pool.get().await.map_err(|e| e.to_string())?;

    //     let rows = client.query(&query, &[]).await.map_err(|e| e.to_string())?;

    //     let mut result = Vec::with_capacity(rows.len());

    //     for row in rows {
    //         let mut map = Map::new();

    //         for col in row.columns() {
    //             let name = col.name().to_string();

    //             let value = match *col.type_() {
    //                 Type::BOOL => json!(row.get::<&str, bool>(&name)),
    //                 Type::INT2 => json!(row.get::<&str, i16>(&name)),
    //                 Type::INT4 => json!(row.get::<&str, i32>(&name)),
    //                 tokio_postgres::types::Type::INT8 => json!(row.get::<&str, i64>(&name)),
    //                 Type::FLOAT4 => json!(row.get::<&str, f32>(&name)),
    //                 Type::FLOAT8 => json!(row.get::<&str, f64>(&name)),
    //                 Type::NUMERIC => json!(row.get::<&str, String>(&name)), // numeric → String, чтобы не терять точность
    //                 Type::TEXT | Type::VARCHAR | Type::BPCHAR | Type::NAME | Type::UUID => {
    //                     json!(row.get::<&str, String>(&name))
    //                 }
    //                 Type::TIMESTAMP | Type::TIMESTAMPTZ | Type::DATE | Type::TIME => {
    //                     json!(row.get::<&str, String>(&name))
    //                 }
    //                 Type::JSON | Type::JSONB => json!(row.get::<&str, String>(&name)), // Value реализует FromSql
    //                 //Type::BYTEA => json!(tokio_postgres::b base64::encode(row.get::<&str, &[u8]>(&name))), // если нужны бинарники
    //                 _ => JsonValue::Null,
    //             };

    //             map.insert(name, value);
    //         }

    //         result.push(JsonValue::Object(map));
    //     }

    //     Ok(result)
    // }

    // async fn rella_get_accounts(self) -> Result<Vec<Account>, String> {
    //     let pool = self
    //         .db
    //         .lock()
    //         .await
    //         .pool
    //         .as_ref()
    //         .ok_or("no connection")?
    //         .clone();

    //     let client: Client = pool.get().await.map_err(|e| e.to_string())?;

    //     let rows = client
    //         .query("SELECT * FROM accounts", &[])
    //         .await
    //         .map_err(|e| e.to_string())?;

    //     let accounts = rows
    //         .into_iter()
    //         .map(|row| Account {
    //             account_id: row.get("id"),
    //             login: row.get("login"),
    //             first_name: row.get("first_name"),
    //             last_name: row.get("last_name"),
    //         })
    //         .collect();

    //     Ok(accounts)
    // }
}
