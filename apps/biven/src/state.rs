use anyhow::{bail, Context, Result};
use duckdb::{params, Connection, OptionalExt};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::image::{ImageRecord, ImportedImage};

#[derive(Debug, Clone)]
pub struct StateStore {
    db_path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterRecord {
    pub id: i64,
    pub name: String,
    pub unit_name: String,
    pub unit_path: PathBuf,
    pub image_name: String,
    pub port: u16,
    pub config_dir: PathBuf,
    pub runtime_socket_dir: PathBuf,
    pub last_active_state: Option<String>,
    pub last_sub_state: Option<String>,
    pub last_exec_main_pid: Option<u32>,
    pub last_probe_ok: bool,
}

#[derive(Debug, Clone)]
pub struct NewClusterRecord {
    pub name: String,
    pub unit_name: String,
    pub unit_path: PathBuf,
    pub image_name: String,
    pub port: u16,
    pub config_dir: PathBuf,
    pub runtime_socket_dir: PathBuf,
}

#[derive(Debug, Clone)]
pub struct StatusSnapshot {
    pub active_state: Option<String>,
    pub sub_state: Option<String>,
    pub exec_main_pid: Option<u32>,
    pub probe_ok: bool,
}

impl StateStore {
    pub fn open(db_path: impl Into<PathBuf>) -> Result<Self> {
        let db_path = db_path.into();
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
        }

        let store = Self { db_path };
        store.migrate()?;
        Ok(store)
    }

    pub fn path(&self) -> &Path {
        &self.db_path
    }

    pub fn add_image(&self, image: &ImportedImage) -> Result<()> {
        let conn = self.connect()?;
        conn.execute(
            r#"
            INSERT INTO image_catalog (
                name,
                image_path,
                root_hash,
                root_hash_signature_path,
                verity_data_path,
                pg_major,
                pg_bin_dir
            ) VALUES (?, ?, ?, ?, ?, ?, ?)
            "#,
            params![
                image.name,
                image.image_path.to_string_lossy(),
                image.root_hash,
                image
                    .root_hash_signature_path
                    .as_ref()
                    .map(|p| p.to_string_lossy().to_string()),
                image
                    .verity_data_path
                    .as_ref()
                    .map(|p| p.to_string_lossy().to_string()),
                i64::from(image.pg_major),
                image.pg_bin_dir,
            ],
        )
        .context("failed to insert image into DuckDB")?;
        Ok(())
    }

    pub fn list_images(&self) -> Result<Vec<ImageRecord>> {
        let conn = self.connect()?;
        let mut stmt = conn.prepare(
            r#"
            SELECT id, name, image_path, root_hash, root_hash_signature_path, verity_data_path, pg_major, pg_bin_dir
            FROM image_catalog
            ORDER BY id ASC
            "#,
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ImageRecord {
                id: row.get(0)?,
                name: row.get(1)?,
                image_path: PathBuf::from(row.get::<_, String>(2)?),
                root_hash: row.get(3)?,
                root_hash_signature_path: row.get::<_, Option<String>>(4)?.map(PathBuf::from),
                verity_data_path: row.get::<_, Option<String>>(5)?.map(PathBuf::from),
                pg_major: u16::try_from(row.get::<_, i64>(6)?).unwrap_or(18),
                pg_bin_dir: row.get(7)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .context("failed to decode image rows")
    }

    pub fn find_image_by_name(&self, image_name: &str) -> Result<ImageRecord> {
        let conn = self.connect()?;
        let row = conn
            .query_row(
                r#"
                SELECT id, name, image_path, root_hash, root_hash_signature_path, verity_data_path, pg_major, pg_bin_dir
                FROM image_catalog
                WHERE name = ?
                "#,
                params![image_name],
                |row| {
                    Ok(ImageRecord {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        image_path: PathBuf::from(row.get::<_, String>(2)?),
                        root_hash: row.get(3)?,
                        root_hash_signature_path: row
                            .get::<_, Option<String>>(4)?
                            .map(PathBuf::from),
                        verity_data_path: row
                            .get::<_, Option<String>>(5)?
                            .map(PathBuf::from),
                        pg_major: u16::try_from(row.get::<_, i64>(6)?).unwrap_or(18),
                        pg_bin_dir: row.get(7)?,
                    })
                },
            )
            .optional()?;

        row.with_context(|| format!("image not found: {image_name}"))
    }

    pub fn insert_cluster(&self, cluster: &NewClusterRecord) -> Result<()> {
        let conn = self.connect()?;
        conn.execute(
            r#"
            INSERT INTO clusters (
                name,
                unit_name,
                unit_path,
                image_name,
                port,
                config_dir,
                runtime_socket_dir
            ) VALUES (?, ?, ?, ?, ?, ?, ?)
            "#,
            params![
                cluster.name,
                cluster.unit_name,
                cluster.unit_path.to_string_lossy(),
                cluster.image_name,
                i64::from(cluster.port),
                cluster.config_dir.to_string_lossy(),
                cluster.runtime_socket_dir.to_string_lossy(),
            ],
        )
        .context("failed to insert cluster into DuckDB")?;
        Ok(())
    }

    pub fn list_clusters(&self) -> Result<Vec<ClusterRecord>> {
        let conn = self.connect()?;
        let mut stmt = conn.prepare(
            r#"
            SELECT id, name, unit_name, unit_path, image_name, port, config_dir, runtime_socket_dir,
                   last_active_state, last_sub_state, last_exec_main_pid, last_probe_ok
            FROM clusters
            ORDER BY id ASC
            "#,
        )?;
        let rows = stmt.query_map([], decode_cluster)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .context("failed to decode cluster rows")
    }

    pub fn find_cluster_by_name(&self, name: &str) -> Result<ClusterRecord> {
        let conn = self.connect()?;
        let cluster = conn
            .query_row(
                r#"
                SELECT id, name, unit_name, unit_path, image_name, port, config_dir, runtime_socket_dir,
                       last_active_state, last_sub_state, last_exec_main_pid, last_probe_ok
                FROM clusters
                WHERE name = ?
                "#,
                params![name],
                decode_cluster,
            )
            .optional()?;

        cluster.with_context(|| format!("cluster not found: {name}"))
    }

    pub fn update_cluster_image(&self, cluster_name: &str, image_name: &str) -> Result<()> {
        let conn = self.connect()?;
        let affected = conn.execute(
            r#"
            UPDATE clusters
               SET image_name = ?,
                   updated_at = CURRENT_TIMESTAMP
             WHERE name = ?
            "#,
            params![image_name, cluster_name],
        )?;

        if affected == 0 {
            bail!("cluster not found: {cluster_name}");
        }

        Ok(())
    }

    pub fn persist_status(&self, cluster_name: &str, snapshot: &StatusSnapshot) -> Result<()> {
        let conn = self.connect()?;
        let affected = conn.execute(
            r#"
            UPDATE clusters
               SET last_active_state = ?,
                   last_sub_state = ?,
                   last_exec_main_pid = ?,
                   last_probe_ok = ?,
                   updated_at = CURRENT_TIMESTAMP
             WHERE name = ?
            "#,
            params![
                snapshot.active_state,
                snapshot.sub_state,
                snapshot.exec_main_pid.map(i64::from),
                snapshot.probe_ok,
                cluster_name,
            ],
        )?;

        if affected == 0 {
            bail!("cluster not found: {cluster_name}");
        }

        Ok(())
    }

    fn connect(&self) -> Result<Connection> {
        Connection::open(&self.db_path)
            .with_context(|| format!("failed to open DuckDB at {}", self.db_path.display()))
    }

    fn migrate(&self) -> Result<()> {
        let conn = self.connect()?;
        conn.execute_batch(
            r#"
            BEGIN TRANSACTION;

            CREATE SEQUENCE IF NOT EXISTS image_id_seq;
            CREATE TABLE IF NOT EXISTS image_catalog (
                id BIGINT PRIMARY KEY DEFAULT nextval('image_id_seq'),
                name TEXT NOT NULL UNIQUE,
                image_path TEXT NOT NULL,
                root_hash TEXT NOT NULL,
                root_hash_signature_path TEXT,
                verity_data_path TEXT,
                pg_major BIGINT NOT NULL,
                pg_bin_dir TEXT NOT NULL,
                created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
            );

            CREATE SEQUENCE IF NOT EXISTS cluster_id_seq;
            CREATE TABLE IF NOT EXISTS clusters (
                id BIGINT PRIMARY KEY DEFAULT nextval('cluster_id_seq'),
                name TEXT NOT NULL UNIQUE,
                unit_name TEXT NOT NULL UNIQUE,
                unit_path TEXT NOT NULL,
                image_name TEXT NOT NULL,
                port BIGINT NOT NULL UNIQUE,
                config_dir TEXT NOT NULL,
                runtime_socket_dir TEXT NOT NULL,
                last_active_state TEXT,
                last_sub_state TEXT,
                last_exec_main_pid BIGINT,
                last_probe_ok BOOLEAN NOT NULL DEFAULT FALSE,
                created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
            );

            COMMIT;
            "#,
        )
        .context("failed to migrate DuckDB schema")?;
        Ok(())
    }
}

fn decode_cluster(row: &duckdb::Row<'_>) -> duckdb::Result<ClusterRecord> {
    Ok(ClusterRecord {
        id: row.get(0)?,
        name: row.get(1)?,
        unit_name: row.get(2)?,
        unit_path: PathBuf::from(row.get::<_, String>(3)?),
        image_name: row.get(4)?,
        port: u16::try_from(row.get::<_, i64>(5)?).unwrap_or(55432),
        config_dir: PathBuf::from(row.get::<_, String>(6)?),
        runtime_socket_dir: PathBuf::from(row.get::<_, String>(7)?),
        last_active_state: row.get(8)?,
        last_sub_state: row.get(9)?,
        last_exec_main_pid: row.get::<_, Option<i64>>(10)?.map(|v| v as u32),
        last_probe_ok: row.get(11)?,
    })
}
