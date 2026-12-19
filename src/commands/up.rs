use anyhow::{bail, Context, Result};
use std::env;

use crate::compose;
use crate::config;
use crate::ctx;
use crate::docker;

pub fn run(services: &[String]) -> Result<()> {
    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, _) = config::load_from_dir(&cwd)?;

    if cfg.services.is_empty() {
        bail!("No services configured in dock.toml. Run `dock add <service>` first.");
    }
    cfg.validate_services(services)?;

    let compose_file = compose::write_ephemeral_compose(&cfg)?;
    let mut cmd = docker::compose_command(&cfg.project, &compose_file);
    cmd.args(["up", "-d", "--wait"]);
    cmd.args(services);

    if cfg.use_ctx {
        if let Some(ctx_data) = ctx::try_export() {
            for (k, v) in ctx_data.config {
                cmd.env(k, v);
            }
        }
    }

    let status = docker::run_inherited(&mut cmd, "Failed to invoke `docker compose up`")?;
    docker::ensure_success(status, "`docker compose up`")
}
