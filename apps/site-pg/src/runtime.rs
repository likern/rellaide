use std::ffi::OsStr;
use std::process::{Command, ExitStatus, Stdio};

use anyhow::{Context, Result, bail};

use crate::config::SitePgConfig;

pub trait ContainerRuntime {
    fn up(&self) -> Result<()>;
    fn down(&self) -> Result<()>;
    fn remove_volume(&self) -> Result<()>;
    fn status(&self) -> Result<()>;
    fn logs(&self) -> Result<()>;
    fn psql(&self) -> Result<()>;
    fn pg_isready(&self) -> Result<bool>;
    fn run_site_api(&self, cfg: &SitePgConfig) -> Result<()>;
}

#[derive(Debug, Clone)]
pub struct ContainerCliRuntime {
    pub bin: String,
    pub cfg: SitePgConfig,
}

impl ContainerCliRuntime {
    pub fn new(bin: impl Into<String>, cfg: SitePgConfig) -> Result<Self> {
        let bin = bin.into();
        which::which(&bin).with_context(|| format!("не найден runtime binary `{bin}`"))?;
        Ok(Self { bin, cfg })
    }

    pub fn up(&self) -> Result<()> {
        self.ensure_volume()?;
        self.build_image()?;
        self.down()?;
        self.run_detached_container()?;
        Ok(())
    }

    pub fn down(&self) -> Result<()> {
        self.run_allow_failure(["stop", "-t", "5", self.cfg.pg_container_name.as_str()])?;
        self.run_allow_failure(["rm", "-f", self.cfg.pg_container_name.as_str()])?;
        Ok(())
    }

    pub fn remove_volume(&self) -> Result<()> {
        self.run_allow_failure(["volume", "rm", "-f", self.cfg.pg_volume_name.as_str()])?;
        Ok(())
    }

    pub fn status(&self) -> Result<()> {
        let status = Command::new(&self.bin)
            .arg("ps")
            .arg("-a")
            .arg("--filter")
            .arg(format!("name={}", self.cfg.pg_container_name))
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .with_context(|| format!("не удалось запустить `{}`", self.bin))?;

        if !status.success() {
            bail!("команда статуса завершилась с кодом {status}");
        }
        Ok(())
    }

    pub fn logs(&self) -> Result<()> {
        let status = Command::new(&self.bin)
            .arg("logs")
            .arg("-f")
            .arg(&self.cfg.pg_container_name)
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .with_context(|| format!("не удалось показать логи через `{}`", self.bin))?;

        if !status.success() {
            bail!("просмотр логов завершился с кодом {status}");
        }
        Ok(())
    }

    pub fn psql(&self) -> Result<()> {
        let status = Command::new(&self.bin)
            .args([
                "exec",
                "-it",
                self.cfg.pg_container_name.as_str(),
                "psql",
                "-U",
                self.cfg.pg_user.as_str(),
                "-d",
                self.cfg.pg_database.as_str(),
            ])
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .with_context(|| format!("не удалось открыть psql через `{}`", self.bin))?;

        if !status.success() {
            bail!("psql завершился с кодом {status}");
        }
        Ok(())
    }

    pub fn pg_isready(&self) -> Result<bool> {
        let status = Command::new(&self.bin)
            .args([
                "exec",
                self.cfg.pg_container_name.as_str(),
                "pg_isready",
                "-U",
                self.cfg.pg_user.as_str(),
                "-d",
                self.cfg.pg_database.as_str(),
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();

        match status {
            Ok(status) => Ok(status.success()),
            Err(_) => Ok(false),
        }
    }

    pub fn run_site_api(&self, cfg: &SitePgConfig) -> Result<()> {
        let mut cmd = Command::new("cargo");
        cmd.current_dir(&cfg.workspace_root)
            .args(["run", "-p", cfg.site_api_package_name.as_str()])
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit());

        for (key, value) in cfg.site_api_env_pairs()? {
            cmd.env(key, value);
        }

        let status = cmd.status().context("не удалось запустить cargo run -p site-api")?;
        if !status.success() {
            bail!("site-api завершился с кодом {status}");
        }
        Ok(())
    }

    fn ensure_volume(&self) -> Result<()> {
        let status = Command::new(&self.bin)
            .args(["volume", "create", self.cfg.pg_volume_name.as_str()])
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .with_context(|| format!("не удалось создать volume через `{}`", self.bin))?;

        if !status.success() {
            bail!("создание volume завершилось с кодом {status}");
        }
        Ok(())
    }

    fn build_image(&self) -> Result<()> {
        let status = Command::new(&self.bin)
            .current_dir(&self.cfg.workspace_root)
            .args([
                OsStr::new("build"),
                OsStr::new("-t"),
                OsStr::new(&self.cfg.pg_image_name),
                OsStr::new("-f"),
                self.cfg.containerfile_path.as_os_str(),
                self.cfg.containerfile_path.parent().expect("containerfile parent").as_os_str(),
            ])
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .with_context(|| format!("не удалось собрать образ через `{}`", self.bin))?;

        if !status.success() {
            bail!("сборка образа завершилась с кодом {status}");
        }
        Ok(())
    }

    fn run_detached_container(&self) -> Result<()> {
        let port_mapping = format!("127.0.0.1:{}:5432", self.cfg.pg_port);
        let volume_mapping = format!("{}:/var/lib/postgresql/data", self.cfg.pg_volume_name);

        let status = Command::new(&self.bin)
            .args([
                "run",
                "-d",
                "--name",
                self.cfg.pg_container_name.as_str(),
                "-p",
                &port_mapping,
                "-v",
                &volume_mapping,
                "-e",
                &format!("POSTGRES_USER={}", self.cfg.pg_user),
                "-e",
                &format!("POSTGRES_PASSWORD={}", self.cfg.pg_password),
                "-e",
                &format!("POSTGRES_DB={}", self.cfg.pg_database),
                self.cfg.pg_image_name.as_str(),
            ])
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .with_context(|| format!("не удалось запустить контейнер через `{}`", self.bin))?;

        if !status.success() {
            bail!("запуск контейнера завершился с кодом {status}");
        }
        Ok(())
    }

    fn run_allow_failure<I, S>(&self, args: I) -> Result<ExitStatus>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        Command::new(&self.bin)
            .args(args)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .with_context(|| format!("не удалось запустить `{}`", self.bin))
    }
}
