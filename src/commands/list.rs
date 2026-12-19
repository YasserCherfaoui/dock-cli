use anyhow::{Context, Result};
use std::env;

use crate::config;
use crate::docker;

pub fn run() -> Result<()> {
    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, _) = config::load_from_dir(&cwd)?;

    if cfg.services.is_empty() {
        println!("No services configured in dock.toml. Run `dock add <service>` to get started.");
        return Ok(());
    }

    let states = docker::status_map(&cfg.project);

    println!("{:<16} {:<32} {:<24} {}", "SERVICE", "IMAGE", "PORTS", "STATUS");
    for svc in &cfg.services {
        let ports = if svc.ports.is_empty() {
            "-".to_string()
        } else {
            svc.ports.join(", ")
        };
        let status = states
            .get(&svc.name)
            .map(String::as_str)
            .unwrap_or("stopped");
        println!("{:<16} {:<32} {:<24} {}", svc.name, svc.image, ports, status);
    }

    Ok(())
}
