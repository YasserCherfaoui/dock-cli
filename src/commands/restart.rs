use anyhow::{Context, Result};
use std::env;

use crate::compose;
use crate::config;
use crate::docker;

pub fn run(services: &[String]) -> Result<()> {
    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, _) = config::load_from_dir(&cwd)?;
    cfg.validate_services(services)?;

    let compose_file = compose::write_ephemeral_compose(&cfg)?;
    let mut cmd = docker::compose_command(&cfg.project, &compose_file);
    cmd.arg("restart");
    cmd.args(services);

    let status = docker::run_inherited(&mut cmd, "Failed to invoke `docker compose restart`")?;
    docker::ensure_success(status, "`docker compose restart`")
}
