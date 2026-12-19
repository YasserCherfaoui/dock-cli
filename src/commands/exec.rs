use anyhow::{Context, Result};
use std::env;

use crate::compose;
use crate::config;
use crate::docker;

pub fn run(service: &str, args: &[String]) -> Result<()> {
    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, _) = config::load_from_dir(&cwd)?;
    cfg.validate_services(&[service.to_string()])?;

    let compose_file = compose::write_ephemeral_compose(&cfg)?;
    let mut cmd = docker::compose_command(&cfg.project, &compose_file);
    cmd.args(["exec", service]);
    cmd.args(args);

    let status = docker::run_inherited(&mut cmd, "Failed to invoke `docker compose exec`")?;
    if let Some(code) = status.code() {
        if code != 0 {
            std::process::exit(code);
        }
        return Ok(());
    }
    docker::ensure_success(status, "`docker compose exec`")
}
