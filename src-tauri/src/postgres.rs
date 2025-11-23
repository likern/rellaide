use deadpool_postgres::{Client, Config, Manager, Pool, Runtime};
use postgres_types::Type;
use serde::{Deserialize, Serialize};
use serde_json::json;
use serde_json::{Map, Value as JsonValue};
use std::ops::Index;
use std::str::FromStr;
use std::sync::Arc;
use taurpc::{procedures, resolvers};
use tokio_postgres::Error as PgError;
use tokio_postgres::{Config as PgConfig, NoTls};

// #[derive(Default)]
// pub struct DbState {
//     client: Mutex<Option<Arc<Client>>>,
// }

#[derive(Default)]
pub struct DbState {
    pub pool: Option<Pool>,
    pub conn_str: Option<String>,
}

#[derive(Serialize, Deserialize, specta::Type, Debug, Clone)]
pub struct Account {
    account_id: i32,
    login: String,
    first_name: String,
    last_name: String,
}

#[procedures(export_to = "../src/api/api.ts")]
pub trait RellaApi {
    async fn rella_get_accounts() -> Result<Vec<Account>, String>;
    async fn rella_pg_db_connect(conn_str: String) -> Result<String, String>;
    async fn rella_pg_db_run_sql(query: String) -> Result<Vec<serde_json::Value>, String>;
}

#[derive(Clone)] // обязятельно Clone
pub struct RellaApiImpl {
    pub db: Arc<tokio::sync::Mutex<DbState>>, // или RwLock, если читаешь часто
                                              // если нужно несколько разных состояний – просто ещё поля сюда
}

#[resolvers]
impl RellaApi for RellaApiImpl {
    async fn rella_pg_db_connect(self, conn_str: String) -> Result<String, String> {
        let mut db = self.db.lock().await;

        db.conn_str = Some(conn_str.clone());

        // ← Этот способ работает ВО ВСЕХ версиях deadpool-postgres без исключений
        let pg_config = conn_str.parse::<PgConfig>().map_err(|e| e.to_string())?;

        let manager = Manager::new(pg_config, NoTls);

        let pool = Pool::builder(manager)
            .runtime(Runtime::Tokio1)
            .build()
            .map_err(|e| e.to_string())?;

        db.pool = Some(pool);

        Ok("connected".into())
    }

    async fn rella_pg_db_run_sql(self, query: String) -> Result<Vec<JsonValue>, String> {
        let pool = self
            .db
            .lock()
            .await
            .pool
            .as_ref()
            .ok_or("no connection")?
            .clone();

        let client: Client = pool.get().await.map_err(|e| e.to_string())?;

        let rows = client.query(&query, &[]).await.map_err(|e| e.to_string())?;

        let mut result = Vec::with_capacity(rows.len());

        for row in rows {
            let mut map = Map::new();

            for col in row.columns() {
                let name = col.name().to_string();

                let value = match *col.type_() {
                    Type::BOOL => json!(row.get::<&str, bool>(&name)),
                    Type::INT2 => json!(row.get::<&str, i16>(&name)),
                    Type::INT4 => json!(row.get::<&str, i32>(&name)),
                    tokio_postgres::types::Type::INT8 => json!(row.get::<&str, i64>(&name)),
                    Type::FLOAT4 => json!(row.get::<&str, f32>(&name)),
                    Type::FLOAT8 => json!(row.get::<&str, f64>(&name)),
                    Type::NUMERIC => json!(row.get::<&str, String>(&name)), // numeric → String, чтобы не терять точность
                    Type::TEXT | Type::VARCHAR | Type::BPCHAR | Type::NAME | Type::UUID => {
                        json!(row.get::<&str, String>(&name))
                    }
                    Type::TIMESTAMP | Type::TIMESTAMPTZ | Type::DATE | Type::TIME => {
                        json!(row.get::<&str, String>(&name))
                    }
                    Type::JSON | Type::JSONB => json!(row.get::<&str, String>(&name)), // Value реализует FromSql
                    //Type::BYTEA => json!(tokio_postgres::b base64::encode(row.get::<&str, &[u8]>(&name))), // если нужны бинарники
                    _ => JsonValue::Null,
                };

                map.insert(name, value);
            }

            result.push(JsonValue::Object(map));
        }

        Ok(result)
    }

    async fn rella_get_accounts(self) -> Result<Vec<Account>, String> {
        let pool = self
            .db
            .lock()
            .await
            .pool
            .as_ref()
            .ok_or("no connection")?
            .clone();

        let client: Client = pool.get().await.map_err(|e| e.to_string())?;

        let rows = client
            .query("SELECT * FROM accounts", &[])
            .await
            .map_err(|e| e.to_string())?;

        let accounts = rows
            .into_iter()
            .map(|row| Account {
                account_id: row.get("id"),
                login: row.get("login"),
                first_name: row.get("first_name"),
                last_name: row.get("last_name"),
            })
            .collect();

        Ok(accounts)
    }
}
