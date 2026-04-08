use std::fs;

use anyhow::{Context, Result};

use crate::config::SitePgConfig;

pub fn write_site_api_env_file(cfg: &SitePgConfig) -> Result<()> {
    if let Some(parent) = cfg.generated_site_api_env_path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("не удалось создать директорию {}", parent.display()))?;
    }

    let body = cfg.generated_site_api_env_lines()?.join("\n") + "\n";
    fs::write(&cfg.generated_site_api_env_path, body).with_context(|| {
        format!(
            "не удалось записать {}",
            cfg.generated_site_api_env_path.display()
        )
    })?;
    Ok(())
}
