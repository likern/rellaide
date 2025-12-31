use uuid::Uuid;

#[taurpc::ipc_type]
pub struct ConnectionData {
    pub host: Option<String>,
    pub port: Option<String>,
    pub dbname: Option<String>,
    pub user: Option<String>,
    pub password: Option<String>,
    pub options: Option<String>,
}

pub struct Connection {
    pub id: Uuid,
    pub cluster_id: i64,
    pub host: String,
    pub port: u16,
    pub dbname: String,
    pub user: String,
    pub options: String,
    pub has_password: bool,
}

// CREATE TYPE IF NOT EXISTS CONNECTION AS STRUCT (
//   id UUID PRIMARY KEY DEFAULT uuidv7(),
//   cluster_id INT8 NOT NULL,
//   host TEXT NOT NULL,
//   port UINT8 NOT NULL,
//   dbname TEXT NOT NULL,
//   user TEXT NOT NULL,
//   options TEXT,
//   has_password BOOLEAN NOT NULL DEFAULT FALSE
// );
