use taurpc::resolvers;

use crate::{
    db::{DBError, DatabaseAPI},
    postgresql::{ConnectionData, CreatePoolError, DatabasePool, Key, PostgreSQL},
};

#[resolvers]
impl DatabaseAPI for PostgreSQL {
    async fn connect(self, conn: ConnectionData) -> Result<String, DBError> {
        // let dbpool = DatabasePool::from(conn).await?;
        // let key: Key = (dbpool.cluster_id, dbpool.dbname.clone());
        // self.pool.add_pool(key, dbpool);
        Ok("Connected successfully".to_string())
    }
}
