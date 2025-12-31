use taurpc::resolvers;

use crate::{
    db::{DBError, DBSuccess, DatabaseAPI},
    postgresql::{ConnectionData, DatabasePool, HeartBeat, Key, PostgreSQL},
};

#[resolvers]
impl DatabaseAPI for PostgreSQL {
    async fn connect(self, conn: ConnectionData) -> Result<DBSuccess, DBError> {
      let has_password = conn.pa
        let hbpool_conn = conn.clone();
        let dbpool = DatabasePool::from(conn).await.map_err(DBError::from)?;
        let key: Key = (dbpool.cluster_id, dbpool.dbname.clone());
        self.pool.add_pool(key, dbpool).await;

        let hbpool = HeartBeat::from(hbpool_conn).await.map_err(DBError::from)?;
        let hb = self.heartbeat.clone();
        self.heartbeat
            .add_heartbeat(hbpool.cluster_id, hbpool)
            .await;

        let success = hb
            .start()
            .await
            .map(DBSuccess::from)
            .map_err(DBError::from)?;

        Ok(success)
    }
}
