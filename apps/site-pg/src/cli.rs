use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum RuntimeArg {
    Auto,
    Podman,
    Docker,
}

#[derive(Debug, Parser)]
#[command(name = "site-pg")]
#[command(about = "Podman-first PostgreSQL control plane for the Rellabs monorepo")]
pub struct Cli {
    #[arg(long, global = true, value_enum, env = "SITE_PG_RUNTIME", default_value = "auto")]
    pub runtime: RuntimeArg,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Build image, create volume, run PostgreSQL container, wait until ready.
    Up,
    /// Stop and remove PostgreSQL container.
    Down,
    /// Destroy container + volume, recreate everything, run migrations.
    Reset,
    /// Show runtime status for the PostgreSQL container.
    Status,
    /// Stream PostgreSQL logs.
    Logs,
    /// Open psql inside the running PostgreSQL container.
    Psql,
    /// Apply SQL migrations from apps/site-api/migrations.
    Migrate,
    /// Generate .env/site-api.dev.generated.env.
    WriteEnv,
    /// Up + migrate + generate env + run `cargo run -p site-api`.
    Dev,
}
