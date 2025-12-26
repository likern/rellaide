#[taurpc::ipc_type]
pub struct ConnectionData {
    pub host: Option<String>,
    pub port: Option<String>,
    pub dbname: Option<String>,
    pub user: Option<String>,
    pub password: Option<String>,
    pub options: Option<String>,
}

impl Into<crate::postgresql::ConnectionData> for ConnectionData {
    fn into(self) -> crate::postgresql::ConnectionData {
        crate::postgresql::ConnectionData {
            host: self.host,
            port: self.port,
            dbname: self.dbname,
            user: self.user,
            password: self.password,
            options: self.options,
        }
    }
}
