use anyhow::Result;

use crate::config::SitePgConfig;
use crate::runtime::{ContainerCliRuntime, ContainerRuntime};

pub struct DockerCliRuntime {
    inner: ContainerCliRuntime,
}

impl DockerCliRuntime {
    pub fn new(cfg: SitePgConfig) -> Result<Self> {
        Ok(Self {
            inner: ContainerCliRuntime::new("docker", cfg)?,
        })
    }
}

impl ContainerRuntime for DockerCliRuntime {
    fn up(&self) -> Result<()> {
        self.inner.up()
    }

    fn down(&self) -> Result<()> {
        self.inner.down()
    }

    fn remove_volume(&self) -> Result<()> {
        self.inner.remove_volume()
    }

    fn status(&self) -> Result<()> {
        self.inner.status()
    }

    fn logs(&self) -> Result<()> {
        self.inner.logs()
    }

    fn psql(&self) -> Result<()> {
        self.inner.psql()
    }

    fn pg_isready(&self) -> Result<bool> {
        self.inner.pg_isready()
    }

    fn run_site_api(&self, cfg: &SitePgConfig) -> Result<()> {
        self.inner.run_site_api(cfg)
    }
}
