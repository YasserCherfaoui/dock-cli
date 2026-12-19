use anyhow::{bail, Context, Result};
use std::env;

use crate::config::{self, CONFIG_FILE_NAME};
use crate::presets;

pub fn run(service: &str, image: Option<&str>, ports: &[String]) -> Result<()> {
    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (mut cfg, path) = config::load_from_dir(&cwd)?;

    let svc = presets::build_service(service, image, ports)?;
    if cfg.has_service(&svc.name) {
        bail!(
            "Service '{}' already exists in {CONFIG_FILE_NAME}.",
            svc.name
        );
    }

    let ports_display = if svc.ports.is_empty() {
        "none".to_string()
    } else {
        svc.ports.join(", ")
    };

    println!(
        "Added '{}' ({}) — ports: {}",
        svc.name, svc.image, ports_display
    );

    cfg.services.push(svc);
    config::save_to_path(&cfg, &path)?;
    Ok(())
}
