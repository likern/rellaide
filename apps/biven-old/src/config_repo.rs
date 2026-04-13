use anyhow::{Context, Result};
use serde::Serialize;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::image::ImageRecord;
use crate::paths::BivenPaths;

#[derive(Debug, Clone)]
pub struct ClusterConfigPaths {
    pub cluster_dir: PathBuf,
    pub postgresql_conf: PathBuf,
    pub pg_hba_conf: PathBuf,
    pub manifest_toml: PathBuf,
}

#[derive(Debug, Clone)]
pub struct ClusterConfigInput<'a> {
    pub cluster_name: &'a str,
    pub port: u16,
    pub runtime_socket_dir: &'a Path,
    pub image: &'a ImageRecord,
}

pub fn ensure_repo(paths: &BivenPaths) -> Result<()> {
    std::fs::create_dir_all(&paths.config_repo_dir)?;

    let jj_dir = paths.config_repo_dir.join(".jj");
    if jj_dir.exists() {
        return Ok(());
    }

    let status = Command::new("jj")
        .arg("git")
        .arg("init")
        .arg(&paths.config_repo_dir)
        .status()
        .with_context(|| "failed to execute `jj git init`".to_string())?;

    if !status.success() {
        anyhow::bail!(
            "`jj git init {}` failed with status {status}",
            paths.config_repo_dir.display()
        );
    }

    let gitignore = paths.config_repo_dir.join(".gitignore");
    if !gitignore.exists() {
        std::fs::write(&gitignore, b"# managed by biven\n")
            .with_context(|| format!("failed to write {}", gitignore.display()))?;
    }

    snapshot(paths, "biven: initialize config repository")?;
    Ok(())
}

pub fn write_cluster_config(
    paths: &BivenPaths,
    input: &ClusterConfigInput<'_>,
) -> Result<ClusterConfigPaths> {
    let cluster_dir = paths.cluster_config_dir(input.cluster_name);
    std::fs::create_dir_all(&cluster_dir)
        .with_context(|| format!("failed to create {}", cluster_dir.display()))?;

    let postgresql_conf = cluster_dir.join("postgresql.conf");
    let pg_hba_conf = cluster_dir.join("pg_hba.conf");
    let manifest_toml = cluster_dir.join("cluster.toml");

    atomic_write(
        &postgresql_conf,
        &render_postgresql_conf(input.cluster_name, input.port, input.runtime_socket_dir),
    )?;
    atomic_write(&pg_hba_conf, &render_pg_hba_conf())?;

    let manifest = ClusterManifest {
        cluster_name: input.cluster_name.to_owned(),
        port: input.port,
        image_name: input.image.name.clone(),
        image_path: input.image.image_path.display().to_string(),
        root_hash: input.image.root_hash.clone(),
        root_hash_signature_path: input
            .image
            .root_hash_signature_path
            .as_ref()
            .map(|p| p.display().to_string()),
        verity_data_path: input
            .image
            .verity_data_path
            .as_ref()
            .map(|p| p.display().to_string()),
        pg_major: input.image.pg_major,
        pg_bin_dir: input.image.pg_bin_dir.clone(),
    };

    let manifest_text =
        toml::to_string_pretty(&manifest).context("failed to serialize cluster manifest")?;
    atomic_write(&manifest_toml, &manifest_text)?;

    Ok(ClusterConfigPaths {
        cluster_dir,
        postgresql_conf,
        pg_hba_conf,
        manifest_toml,
    })
}

pub fn snapshot(paths: &BivenPaths, message: &str) -> Result<()> {
    let status = Command::new("jj")
        .arg("commit")
        .arg("-m")
        .arg(message)
        .current_dir(&paths.config_repo_dir)
        .stdin(Stdio::null())
        .status()
        .with_context(|| format!("failed to run `jj commit -m {message}`"))?;

    if !status.success() {
        anyhow::bail!(
            "`jj commit` failed in {} with status {status}",
            paths.config_repo_dir.display()
        );
    }

    Ok(())
}

fn atomic_write(path: &Path, content: &str) -> Result<()> {
    let tmp = path.with_extension("tmp");
    let mut file = std::fs::File::create(&tmp)
        .with_context(|| format!("failed to create {}", tmp.display()))?;
    file.write_all(content.as_bytes())
        .with_context(|| format!("failed to write {}", tmp.display()))?;
    file.sync_all()
        .with_context(|| format!("failed to fsync {}", tmp.display()))?;
    std::fs::rename(&tmp, path)
        .with_context(|| format!("failed to rename {} -> {}", tmp.display(), path.display()))?;
    Ok(())
}

fn render_postgresql_conf(cluster_name: &str, port: u16, runtime_socket_dir: &Path) -> String {
    format!(
        concat!(
            "# Managed by biven.\n",
            "cluster_name = '{cluster_name}'\n",
            "listen_addresses = '127.0.0.1'\n",
            "port = {port}\n",
            "unix_socket_directories = '{socket_dir}'\n",
            "password_encryption = scram-sha-256\n",
            "logging_collector = off\n",
            "log_destination = 'stderr'\n",
            "shared_buffers = '256MB'\n",
            "jit = on\n"
        ),
        cluster_name = cluster_name,
        port = port,
        socket_dir = runtime_socket_dir.display(),
    )
}

fn render_pg_hba_conf() -> String {
    concat!(
        "# Managed by biven.\n",
        "# This is intentionally developer-friendly for local debugging.\n",
        "local   all             all                                     peer\n",
        "host    all             all             127.0.0.1/32            trust\n",
        "host    all             all             ::1/128                 trust\n"
    )
    .to_owned()
}

#[derive(Debug, Serialize)]
struct ClusterManifest {
    cluster_name: String,
    port: u16,
    image_name: String,
    image_path: String,
    root_hash: String,
    root_hash_signature_path: Option<String>,
    verity_data_path: Option<String>,
    pg_major: u16,
    pg_bin_dir: String,
}
