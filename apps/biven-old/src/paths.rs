use anyhow::{Context, Result};
use std::env;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct BivenPaths {
    pub root: PathBuf,
    pub db_path: PathBuf,
    pub images_dir: PathBuf,
    pub units_dir: PathBuf,
    pub config_repo_dir: PathBuf,
    pub config_clusters_dir: PathBuf,
    pub runtime_root_hint: PathBuf,
}

impl BivenPaths {
    pub fn discover(override_root: Option<PathBuf>) -> Result<Self> {
        let root = match override_root {
            Some(path) => path,
            None => default_state_home()?.join("biven"),
        };

        let runtime_root_hint = default_runtime_dir()?.join("biven");

        Ok(Self {
            db_path: root.join("state.duckdb"),
            images_dir: root.join("images"),
            units_dir: root.join("units"),
            config_repo_dir: root.join("config"),
            config_clusters_dir: root.join("config").join("clusters"),
            runtime_root_hint,
            root,
        })
    }

    pub fn ensure_layout(&self) -> Result<()> {
        for dir in [
            &self.root,
            &self.images_dir,
            &self.units_dir,
            &self.config_repo_dir,
            &self.config_clusters_dir,
        ] {
            std::fs::create_dir_all(dir)
                .with_context(|| format!("failed to create {}", dir.display()))?;
        }

        Ok(())
    }

    pub fn cluster_config_dir(&self, cluster_name: &str) -> PathBuf {
        self.config_clusters_dir.join(cluster_name)
    }

    pub fn cluster_unit_path(&self, unit_name: &str) -> PathBuf {
        self.units_dir.join(unit_name)
    }

    pub fn managed_image_dir(&self, image_name: &str) -> PathBuf {
        self.images_dir.join(image_name)
    }

    pub fn runtime_socket_dir(&self, cluster_name: &str) -> PathBuf {
        self.runtime_root_hint.join(cluster_name)
    }
}

fn default_state_home() -> Result<PathBuf> {
    if let Some(value) = env::var_os("XDG_STATE_HOME") {
        return Ok(PathBuf::from(value));
    }

    Ok(home_dir()?.join(".local").join("state"))
}

fn default_runtime_dir() -> Result<PathBuf> {
    if let Some(value) = env::var_os("XDG_RUNTIME_DIR") {
        return Ok(PathBuf::from(value));
    }

    let uid = nixless_uid()?;
    Ok(PathBuf::from("/run/user").join(uid.to_string()))
}

fn home_dir() -> Result<PathBuf> {
    env::var_os("HOME")
        .map(PathBuf::from)
        .context("HOME is not set")
}

fn nixless_uid() -> Result<u32> {
    let status =
        std::fs::read_to_string("/proc/self/status").context("failed to read /proc/self/status")?;
    let uid_line = status
        .lines()
        .find(|line| line.starts_with("Uid:"))
        .context("Uid line not found in /proc/self/status")?;
    let uid = uid_line
        .split_whitespace()
        .nth(1)
        .context("effective uid missing in /proc/self/status")?
        .parse::<u32>()
        .context("failed to parse uid")?;
    Ok(uid)
}

pub fn display_path(path: &Path) -> String {
    path.display().to_string()
}
