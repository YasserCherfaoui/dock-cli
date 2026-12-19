use anyhow::{Context, Result};
use std::env;

use crate::compose;
use crate::config;
use crate::docker;

pub fn run(service: &str, follow: bool, tail: Option<usize>) -> Result<()> {
    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, _) = config::load_from_dir(&cwd)?;
    cfg.validate_services(&[service.to_string()])?;

    let compose_file = compose::write_ephemeral_compose(&cfg)?;
    let mut cmd = docker::compose_command(&cfg.project, &compose_file);
    cmd.arg("logs");
    if follow {
        cmd.arg("-f");
    }
    if let Some(lines) = tail {
        cmd.args(["--tail", &lines.to_string()]);
    }
    cmd.arg(service);

    let status = docker::run_inherited(&mut cmd, "Failed to invoke `docker compose logs`")?;
    docker::ensure_success(status, "`docker compose logs`")
}
