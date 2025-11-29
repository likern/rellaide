use crate::postgresql::{ClusterID, ConnectionError};
use std::str::FromStr;
use tokio_postgres::{Client, Config, NoTls};
use tracing::{error, info};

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
