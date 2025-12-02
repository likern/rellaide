#[taurpc::ipc_type]
pub struct ConnectionData {
    pub host: Option<String>,
    pub port: Option<String>,
    pub dbname: Option<String>,
    pub user: Option<String>,
    pub password: Option<String>,
    pub options: Option<String>,
}
