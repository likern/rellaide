use crate::{
    db::DatabaseAPI,
    postgresql::{ClusterID, ConnectionData, PostgreSQL},
};

use taurpc::resolvers;

// #[taurpc::ipc_type]
// pub struct ConnectionData {
//     host: Option<String>,
//     port: Option<String>,
//     dbname: Option<String>,
//     user: Option<String>,
//     password: Option<String>,
//     options: Option<String>,
// }

// pub struct PostgreState {
//     connections: HashMap<ClusterID, HeartBeat>,
//     // Configuration for the database pool
//     //pub config: Config,
//     // Pool of connections for this database instance
//     //pub pool: Pool,
//     // All connection strings which were used for connecting
//     // to this database
//     // pub conn_strings: Vec<String>,
// }

#[resolvers]
impl DatabaseAPI for PostgreSQL {
    // async fn rella_get_nothing(self) -> Result<Vec<String>, String> {
    //     Ok(vec!["Hello".to_string(), "World".to_string()])
    // }

    async fn connect(self, conn: ConnectionData) -> Result<(), ()> {
        Ok(())
    }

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
