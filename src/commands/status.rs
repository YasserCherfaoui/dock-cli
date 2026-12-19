use anyhow::{Context, Result};
use std::env;

use crate::config;
use crate::docker;

pub fn run(json: bool) -> Result<()> {
    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let (cfg, _) = config::load_from_dir(&cwd)?;

    let items = docker::compose_ps(&cfg.project, None)?;

    if json {
        let rendered =
            serde_json::to_string_pretty(&items).context("Failed to serialize status to JSON")?;
        println!("{rendered}");
        return Ok(());
    }

    if items.is_empty() {
        println!("No containers found for project '{}'.", cfg.project);
        return Ok(());
    }

    println!("{:<16} {:<12} {:<12} {}", "SERVICE", "STATE", "HEALTH", "PORTS");
    for item in items {
        println!(
            "{:<16} {:<12} {:<12} {}",
            item.service,
            item.state,
            item.display_health(),
            item.display_ports()
        );
    }

    Ok(())
}
