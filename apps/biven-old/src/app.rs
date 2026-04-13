use anyhow::{Context, Result};
use serde_json::json;
use std::path::Path;
use tokio::time::{Duration, sleep};

use crate::cli::{
    Cli, ClusterCommand, ClusterCreateArgs, ClusterMonitorArgs, ClusterUpgradeArgs, ImageCommand,
    TopLevelCommand,
};
use crate::config_repo::{self, ClusterConfigInput};
use crate::image::ImportedImage;
use crate::paths::{BivenPaths, display_path};
use crate::pg;
use crate::state::{NewClusterRecord, StateStore, StatusSnapshot};
use crate::systemd::UserSystemd;
use crate::unit::{self, UnitInput};

#[derive(Debug, Clone)]
pub struct App {
    paths: BivenPaths,
    store: StateStore,
    systemd: UserSystemd,
}

impl App {
    pub async fn from_cli(cli: &Cli) -> Result<Self> {
        let paths = BivenPaths::discover(cli.base_dir.clone())?;
        paths.ensure_layout()?;
        let store = StateStore::open(paths.db_path.clone())?;
        let systemd = UserSystemd::connect().await?;

        Ok(Self {
            paths,
            store,
            systemd,
        })
    }

    pub async fn run(&self, cli: Cli) -> Result<()> {
        match cli.command {
            TopLevelCommand::Init => self.init().await,
            TopLevelCommand::Paths => self.print_paths(),
            TopLevelCommand::Image { command } => match command {
                ImageCommand::Add(args) => self.image_add(args).await,
                ImageCommand::List => self.image_list(),
            },
            TopLevelCommand::Cluster { command } => match command {
                ClusterCommand::Create(args) => self.cluster_create(args).await,
                ClusterCommand::Start(args) => self.cluster_start(&args.name).await,
                ClusterCommand::Stop(args) => self.cluster_stop(&args.name).await,
                ClusterCommand::Restart(args) => self.cluster_restart(&args.name).await,
                ClusterCommand::Status(args) => self.cluster_status(&args.name).await,
                ClusterCommand::Monitor(args) => self.cluster_monitor(args).await,
                ClusterCommand::Dsn(args) => self.cluster_dsn(&args.name),
                ClusterCommand::BackendPid(args) => self.cluster_backend_pid(&args.name).await,
                ClusterCommand::Upgrade(args) => self.cluster_upgrade(args).await,
                ClusterCommand::RenderUnit(args) => self.cluster_render_unit(&args.name).await,
                ClusterCommand::List => self.cluster_list(),
            },
        }
    }

    async fn init(&self) -> Result<()> {
        config_repo::ensure_repo(&self.paths)?;
        println!(
            "Инициализировано:\n  root: {}\n  duckdb: {}\n  config repo: {}",
            self.paths.root.display(),
            self.store.path().display(),
            self.paths.config_repo_dir.display()
        );
        Ok(())
    }

    fn print_paths(&self) -> Result<()> {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "root": display_path(&self.paths.root),
                "duckdb": display_path(self.store.path()),
                "images_dir": display_path(&self.paths.images_dir),
                "units_dir": display_path(&self.paths.units_dir),
                "config_repo_dir": display_path(&self.paths.config_repo_dir),
                "config_clusters_dir": display_path(&self.paths.config_clusters_dir),
                "runtime_root_hint": display_path(&self.paths.runtime_root_hint),
            }))?
        );
        Ok(())
    }

    async fn image_add(&self, args: crate::cli::ImageAddArgs) -> Result<()> {
        self.init().await?;

        let image = ImportedImage::import_into_store(
            &self.paths,
            &args.name,
            &args.image,
            &args.root_hash_file,
            args.root_hash_signature.as_deref(),
            args.verity_data.as_deref(),
            args.pg_major,
        )?;
        self.store.add_image(&image)?;

        println!(
            "Добавлен image `{}`:\n  root.raw: {}\n  roothash: {}",
            image.name,
            image.image_path.display(),
            image.root_hash
        );
        Ok(())
    }

    fn image_list(&self) -> Result<()> {
        let images = self.store.list_images()?;
        println!("{}", serde_json::to_string_pretty(&images)?);
        Ok(())
    }

    async fn cluster_create(&self, args: ClusterCreateArgs) -> Result<()> {
        self.init().await?;

        let image = self.store.find_image_by_name(&args.image_name)?;
        let config = config_repo::write_cluster_config(
            &self.paths,
            &ClusterConfigInput {
                cluster_name: &args.name,
                port: args.port,
                runtime_socket_dir: &self.paths.runtime_socket_dir(&args.name),
                image: &image,
            },
        )?;

        let rendered_unit = unit::render_unit(&UnitInput {
            cluster_name: &args.name,
            image: &image,
            port: args.port,
            config_dir: &config.cluster_dir,
        })?;

        let unit_path = self.paths.cluster_unit_path(&rendered_unit.unit_name);
        atomic_write(&unit_path, rendered_unit.text.as_bytes())?;
        self.systemd.link_unit_file(&unit_path).await?;

        self.store.insert_cluster(&NewClusterRecord {
            name: args.name.clone(),
            unit_name: rendered_unit.unit_name.clone(),
            unit_path: unit_path.clone(),
            image_name: image.name.clone(),
            port: args.port,
            config_dir: config.cluster_dir.clone(),
            runtime_socket_dir: self.paths.runtime_socket_dir(&args.name),
        })?;

        config_repo::snapshot(
            &self.paths,
            &format!("biven: create cluster {} pinned to {}", args.name, image.name),
        )?;

        println!(
            "Создан cluster `{}`:\n  unit: {}\n  unit file: {}\n  config: {}\n  dsn: {}",
            args.name,
            rendered_unit.unit_name,
            unit_path.display(),
            config.cluster_dir.display(),
            pg::host_dsn(args.port),
        );

        if args.start {
            self.cluster_start(&args.name).await?;
        }

        Ok(())
    }

    async fn cluster_start(&self, cluster_name: &str) -> Result<()> {
        let cluster = self.store.find_cluster_by_name(cluster_name)?;
        self.systemd.reset_failed(&cluster.unit_name).await?;
        self.systemd.start_unit(&cluster.unit_name).await?;
        println!("Запущен {} ({})", cluster.name, cluster.unit_name);
        Ok(())
    }

    async fn cluster_stop(&self, cluster_name: &str) -> Result<()> {
        let cluster = self.store.find_cluster_by_name(cluster_name)?;
        self.systemd.stop_unit(&cluster.unit_name).await?;
        println!("Остановлен {} ({})", cluster.name, cluster.unit_name);
        Ok(())
    }

    async fn cluster_restart(&self, cluster_name: &str) -> Result<()> {
        let cluster = self.store.find_cluster_by_name(cluster_name)?;
        self.systemd.restart_unit(&cluster.unit_name).await?;
        println!("Перезапущен {} ({})", cluster.name, cluster.unit_name);
        Ok(())
    }

    async fn cluster_status(&self, cluster_name: &str) -> Result<()> {
        let cluster = self.store.find_cluster_by_name(cluster_name)?;
        let status = self.systemd.unit_status(&cluster.unit_name).await?;
        let probe = pg::probe(cluster.port).await.ok();
        let snapshot = StatusSnapshot {
            active_state: status.active_state.clone(),
            sub_state: status.sub_state.clone(),
            exec_main_pid: status.exec_main_pid,
            probe_ok: probe.as_ref().map(|p| p.probe_ok).unwrap_or(false),
        };
        self.store.persist_status(cluster_name, &snapshot)?;

        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "cluster": cluster,
                "systemd": status,
                "postgres": probe,
            }))?
        );
        Ok(())
    }

    async fn cluster_monitor(&self, args: ClusterMonitorArgs) -> Result<()> {
        let cluster = self.store.find_cluster_by_name(&args.name)?;
        self.systemd.subscribe().await?;

        loop {
            let status = self.systemd.unit_status(&cluster.unit_name).await?;
            let probe = pg::probe(cluster.port).await.ok();
            let snapshot = StatusSnapshot {
                active_state: status.active_state.clone(),
                sub_state: status.sub_state.clone(),
                exec_main_pid: status.exec_main_pid,
                probe_ok: probe.as_ref().map(|p| p.probe_ok).unwrap_or(false),
            };
            self.store.persist_status(&cluster.name, &snapshot)?;

            println!(
                "{}",
                serde_json::to_string(&json!({
                    "cluster": &cluster.name,
                    "active_state": status.active_state,
                    "sub_state": status.sub_state,
                    "exec_main_pid": status.exec_main_pid,
                    "probe_ok": probe.as_ref().map(|p| p.probe_ok).unwrap_or(false),
                    "backend_pid": probe.as_ref().and_then(|p| p.backend_pid),
                }))?
            );

            sleep(Duration::from_millis(args.interval_ms)).await;
        }
    }

    fn cluster_dsn(&self, cluster_name: &str) -> Result<()> {
        let cluster = self.store.find_cluster_by_name(cluster_name)?;
        println!("{}", pg::host_dsn(cluster.port));
        Ok(())
    }

    async fn cluster_backend_pid(&self, cluster_name: &str) -> Result<()> {
        let cluster = self.store.find_cluster_by_name(cluster_name)?;
        let probe = pg::probe(cluster.port).await?;
        println!(
            "cluster={} backend_pid={} dsn='{}'",
            cluster.name,
            probe.backend_pid
                .context("server replied but pg_backend_pid() is missing")?,
            pg::host_dsn(cluster.port),
        );
        Ok(())
    }

    async fn cluster_upgrade(&self, args: ClusterUpgradeArgs) -> Result<()> {
        let cluster = self.store.find_cluster_by_name(&args.name)?;
        let image = self.store.find_image_by_name(&args.image_name)?;

        let _config = config_repo::write_cluster_config(
            &self.paths,
            &ClusterConfigInput {
                cluster_name: &cluster.name,
                port: cluster.port,
                runtime_socket_dir: &cluster.runtime_socket_dir,
                image: &image,
            },
        )?;

        let rendered_unit = unit::render_unit(&UnitInput {
            cluster_name: &cluster.name,
            image: &image,
            port: cluster.port,
            config_dir: &cluster.config_dir,
        })?;
        atomic_write(cluster.unit_path.as_path(), rendered_unit.text.as_bytes())?;
        self.systemd.link_unit_file(&cluster.unit_path).await?;
        self.store.update_cluster_image(&cluster.name, &image.name)?;

        config_repo::snapshot(
            &self.paths,
            &format!("biven: upgrade cluster {} -> {}", cluster.name, image.name),
        )?;

        if args.restart {
            self.systemd.restart_unit(&cluster.unit_name).await?;
        }

        println!(
            "Cluster `{}` переведён на image `{}`. restart={}",
            cluster.name, image.name, args.restart
        );
        Ok(())
    }

    async fn cluster_render_unit(&self, cluster_name: &str) -> Result<()> {
        let cluster = self.store.find_cluster_by_name(cluster_name)?;
        let image = self.store.find_image_by_name(&cluster.image_name)?;
        let rendered_unit = unit::render_unit(&UnitInput {
            cluster_name: &cluster.name,
            image: &image,
            port: cluster.port,
            config_dir: &cluster.config_dir,
        })?;
        println!("{}", rendered_unit.text);
        Ok(())
    }

    fn cluster_list(&self) -> Result<()> {
        let clusters = self.store.list_clusters()?;
        println!("{}", serde_json::to_string_pretty(&clusters)?);
        Ok(())
    }
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)
        .with_context(|| format!("failed to write {}", tmp.display()))?;
    std::fs::rename(&tmp, path)
        .with_context(|| format!("failed to rename {} -> {}", tmp.display(), path.display()))?;
    Ok(())
}
