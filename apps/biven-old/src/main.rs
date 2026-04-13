mod app;
mod cli;
mod config_repo;
mod image;
mod paths;
mod pg;
mod state;
mod systemd;
mod unit;

use anyhow::Result;
use app::App;
use clap::Parser;
use cli::Cli;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .compact()
        .init();

    let cli = Cli::parse();
    let app = App::from_cli(&cli).await?;
    app.run(cli).await
}
