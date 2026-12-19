use anyhow::{Context, Result};
use std::env;

use crate::compose;
use crate::config;
use crate::docker;

pub fn run(volumes: bool) -> Result<()> {
    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, _) = config::load_from_dir(&cwd)?;

    let compose_file = compose::write_ephemeral_compose(&cfg)?;
    let mut cmd = docker::compose_command(&cfg.project, &compose_file);
    cmd.arg("down");
    if volumes {
        cmd.arg("-v");
    }

    let status = docker::run_inherited(&mut cmd, "Failed to invoke `docker compose down`")?;
    docker::ensure_success(status, "`docker compose down`")
}
