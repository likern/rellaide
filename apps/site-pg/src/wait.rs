use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Result, bail};

use crate::config::SitePgConfig;
use crate::runtime::ContainerRuntime;

pub fn wait_for_postgres(runtime: &dyn ContainerRuntime, cfg: &SitePgConfig) -> Result<()> {
    let timeout = Duration::from_secs(cfg.pg_ready_timeout_secs);
    let deadline = Instant::now() + timeout;

    while Instant::now() < deadline {
        if runtime.pg_isready()? {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(1000));
    }

    bail!(
        "PostgreSQL не стал готов за {} секунд. Проверь `cargo run -p site-pg -- logs`",
        cfg.pg_ready_timeout_secs
    )
}
