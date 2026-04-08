mod cli;
mod config;
mod docker_cli;
mod envfile;
mod migrate;
mod podman_cli;
mod runtime;
mod wait;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use config::SitePgConfig;
use docker_cli::DockerCliRuntime;
use podman_cli::PodmanCliRuntime;
use runtime::ContainerRuntime;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let cfg = SitePgConfig::load(cli.runtime)?;
    let runtime = build_runtime(&cfg)?;

    match cli.command {
        Commands::Up => {
            runtime.up()?;
            wait::wait_for_postgres(runtime.as_ref(), &cfg)?;
            envfile::write_site_api_env_file(&cfg)?;
            println!("PostgreSQL готов. ENV файл: {}", cfg.generated_site_api_env_path.display());
        }
        Commands::Down => runtime.down()?,
        Commands::Reset => {
            runtime.down()?;
            runtime.remove_volume()?;
            runtime.up()?;
            wait::wait_for_postgres(runtime.as_ref(), &cfg)?;
            migrate::run_migrations(&cfg).await?;
            envfile::write_site_api_env_file(&cfg)?;
            println!("Готово: БД пересоздана, миграции применены.");
        }
        Commands::Status => runtime.status()?,
        Commands::Logs => runtime.logs()?,
        Commands::Psql => runtime.psql()?,
        Commands::Migrate => {
            wait::wait_for_postgres(runtime.as_ref(), &cfg)?;
            migrate::run_migrations(&cfg).await?;
        }
        Commands::WriteEnv => {
            envfile::write_site_api_env_file(&cfg)?;
            println!("Сгенерирован {}", cfg.generated_site_api_env_path.display());
        }
        Commands::Dev => {
            runtime.up()?;
            wait::wait_for_postgres(runtime.as_ref(), &cfg)?;
            migrate::run_migrations(&cfg).await?;
            envfile::write_site_api_env_file(&cfg)?;
            runtime.run_site_api(&cfg)?;
        }
    }

    Ok(())
}

fn build_runtime(cfg: &SitePgConfig) -> Result<Box<dyn ContainerRuntime>> {
    Ok(match cfg.runtime {
        config::RuntimeKind::Podman => Box::new(PodmanCliRuntime::new(cfg.clone())?),
        config::RuntimeKind::Docker => Box::new(DockerCliRuntime::new(cfg.clone())?),
    })
}
