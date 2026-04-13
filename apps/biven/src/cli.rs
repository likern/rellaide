use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "biven")]
#[command(about = "Biven PostgreSQL cluster manager for systemd --user + verity-backed RootImage")]
pub struct Cli {
    /// Override the managed base directory. By default: $XDG_STATE_HOME/biven or ~/.local/state/biven
    #[arg(long, global = true)]
    pub base_dir: Option<PathBuf>,

    #[command(subcommand)]
    pub command: TopLevelCommand,
}

#[derive(Debug, Subcommand)]
pub enum TopLevelCommand {
    /// Initialize local state, DuckDB catalog, image store and jj-backed config repo.
    Init,
    /// Manage registered PostgreSQL images.
    Image {
        #[command(subcommand)]
        command: ImageCommand,
    },
    /// Manage PostgreSQL clusters.
    Cluster {
        #[command(subcommand)]
        command: ClusterCommand,
    },
    /// Print derived paths for diagnostics.
    Paths,
}

#[derive(Debug, Subcommand)]
pub enum ImageCommand {
    /// Import a verity-backed image into the managed store.
    Add(ImageAddArgs),
    /// List registered images.
    List,
}

#[derive(Debug, Args)]
pub struct ImageAddArgs {
    #[arg(long)]
    pub name: String,
    #[arg(long)]
    pub image: PathBuf,
    #[arg(long = "root-hash-file")]
    pub root_hash_file: PathBuf,
    #[arg(long = "root-hash-signature")]
    pub root_hash_signature: Option<PathBuf>,
    #[arg(long = "verity-data")]
    pub verity_data: Option<PathBuf>,
    #[arg(long, default_value_t = 18)]
    pub pg_major: u16,
}

#[derive(Debug, Subcommand)]
pub enum ClusterCommand {
    /// Create a new managed cluster.
    Create(ClusterCreateArgs),
    /// Start a managed cluster via the user systemd D-Bus API.
    Start(ClusterNameArgs),
    /// Stop a managed cluster via the user systemd D-Bus API.
    Stop(ClusterNameArgs),
    /// Restart a managed cluster.
    Restart(ClusterNameArgs),
    /// Show current systemd and PostgreSQL probe state.
    Status(ClusterNameArgs),
    /// Poll cluster state and persist it in DuckDB.
    Monitor(ClusterMonitorArgs),
    /// Print a host connection string.
    Dsn(ClusterNameArgs),
    /// Connect and print pg_backend_pid() for the current session.
    BackendPid(ClusterNameArgs),
    /// Atomically switch a cluster to another registered image, rewrite the unit, reload the user manager and optionally restart.
    Upgrade(ClusterUpgradeArgs),
    /// Render the effective unit file to stdout.
    RenderUnit(ClusterNameArgs),
    /// List known clusters.
    List,
}

#[derive(Debug, Args)]
pub struct ClusterCreateArgs {
    #[arg(long)]
    pub name: String,
    #[arg(long = "image")]
    pub image_name: String,
    #[arg(long, default_value_t = 55432)]
    pub port: u16,
    #[arg(long)]
    pub start: bool,
}

#[derive(Debug, Args)]
pub struct ClusterUpgradeArgs {
    #[arg(long)]
    pub name: String,
    #[arg(long = "image")]
    pub image_name: String,
    #[arg(long, default_value_t = true)]
    pub restart: bool,
}

#[derive(Debug, Args)]
pub struct ClusterMonitorArgs {
    #[arg(long)]
    pub name: String,
    #[arg(long, default_value_t = 1000)]
    pub interval_ms: u64,
}

#[derive(Debug, Args)]
pub struct ClusterNameArgs {
    #[arg(long)]
    pub name: String,
}
