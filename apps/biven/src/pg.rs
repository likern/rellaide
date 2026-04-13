use anyhow::{Context, Result};
use serde::Serialize;
use tokio_postgres::NoTls;

#[derive(Debug, Clone, Serialize)]
pub struct PgProbe {
    pub probe_ok: bool,
    pub backend_pid: Option<i32>,
    pub server_version: Option<String>,
}

pub fn host_dsn(port: u16) -> String {
    format!("host=127.0.0.1 port={port} dbname=postgres user={}", current_user())
}

pub async fn probe(port: u16) -> Result<PgProbe> {
    let dsn = host_dsn(port);
    let (client, connection) = tokio_postgres::connect(&dsn, NoTls)
        .await
        .with_context(|| format!("failed to connect to PostgreSQL with `{dsn}`"))?;

    tokio::spawn(async move {
        let _ = connection.await;
    });

    let row = client
        .query_one("select version()::text, pg_backend_pid()::int4", &[])
        .await
        .context("failed to query version() / pg_backend_pid()")?;

    let version: String = row.get(0);
    let backend_pid: i32 = row.get(1);

    Ok(PgProbe {
        probe_ok: true,
        backend_pid: Some(backend_pid),
        server_version: Some(version),
    })
}

fn current_user() -> String {
    std::env::var("USER").unwrap_or_else(|_| "postgres".to_owned())
}
