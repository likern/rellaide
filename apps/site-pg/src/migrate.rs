use anyhow::{Context, Result, bail};
use sqlx::PgPool;
use sqlx::migrate::Migrator;
use sqlx::postgres::PgPoolOptions;

use crate::config::SitePgConfig;

pub async fn run_migrations(cfg: &SitePgConfig) -> Result<()> {
    if !cfg.migrations_dir.exists() {
        bail!(
            "директория миграций не найдена: {}",
            cfg.migrations_dir.display()
        );
    }

    let migrator = Migrator::new(cfg.migrations_dir.clone())
        .await
        .with_context(|| {
            format!(
                "не удалось открыть миграции в {}",
                cfg.migrations_dir.display()
            )
        })?;

    let database_url = cfg.database_url()?;
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&database_url)
        .await
        .with_context(|| format!("не удалось подключиться к БД по {database_url}"))?;

    migrator
        .run(&pool)
        .await
        .context("не удалось применить миграции")?;

    pool.close().await;
    println!("Миграции успешно применены.");
    Ok(())
}
