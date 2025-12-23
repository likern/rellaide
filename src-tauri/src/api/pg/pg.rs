use taurpc::resolvers;

use crate::{
    db::{DBError, DatabaseAPI},
    postgresql::{ConnectionData, DatabasePool, HeartBeat, Key, PostgreSQL},
};

#[resolvers]
impl DatabaseAPI for PostgreSQL {
    async fn connect(self, conn: ConnectionData) -> Result<(), DBError> {
        let hbpool_conn = conn.clone();
        let dbpool = DatabasePool::from(conn).await?;
        let key: Key = (dbpool.cluster_id, dbpool.dbname.clone());
        self.pool.add_pool(key, dbpool).await;

        let hbpool = HeartBeat::from(hbpool_conn).await?;
        let hb = self.heartbeat.clone();
        self.heartbeat
            .add_heartbeat(hbpool.cluster_id, hbpool)
            .await;

        let t = hb.start().await;

        Ok(())
    }
}
