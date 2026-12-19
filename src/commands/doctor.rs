use anyhow::{bail, Context, Result};
use std::env;
use std::net::TcpListener;

use crate::config::{self, parse_host_port, Config, CONFIG_FILE_NAME};
use crate::ctx;
use crate::docker;

pub fn configured_host_ports(cfg: &Config) -> Vec<(String, u16)> {
    let mut result = Vec::new();
    for svc in &cfg.services {
        for mapping in &svc.ports {
            if let Some(port) = parse_host_port(mapping) {
                result.push((svc.name.clone(), port));
            }
        }
    }
    result
}

fn is_port_free(port: u16) -> bool {
    TcpListener::bind(("127.0.0.1", port)).is_ok()
}

pub fn run() -> Result<()> {
    let mut failures = 0usize;

    match docker::check_docker_version() {
        Ok(version) => println!("[ok]   docker CLI: {version}"),
        Err(err) => {
            eprintln!("[fail] docker CLI: {err}");
            failures += 1;
        }
    }

    match docker::check_docker_daemon() {
        Ok(server_version) => println!("[ok]   docker daemon: reachable (server {server_version})"),
        Err(err) => {
            eprintln!("[fail] docker daemon: {err}");
            failures += 1;
        }
    }

    match docker::check_compose_version() {
        Ok(compose_ver) => println!("[ok]   docker compose: v{compose_ver}"),
        Err(err) => {
            eprintln!("[fail] docker compose: {err}");
            failures += 1;
        }
    }

    match ctx::detect_version() {
        Some(ver) => match ctx::try_export() {
            Some(export) => println!(
                "[ok]   ctx: {ver} (active project: {}, env: {})",
                export.project, export.env
            ),
            None => println!("[info] ctx: {ver} (no ctx.toml found in current directory)"),
        },
        None => println!("[info] ctx: not installed (optional)"),
    }

    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let cfg_path = config::config_path(&cwd);
    if cfg_path.exists() {
        match config::load_from_dir(&cwd) {
            Ok((cfg, _)) => {
                let ports = configured_host_ports(&cfg);
                if ports.is_empty() {
                    println!("[ok]   {CONFIG_FILE_NAME}: valid (no host ports configured)");
                } else {
                    for (svc_name, port) in ports {
                        if is_port_free(port) {
                            println!("[ok]   port {port} ({svc_name}): available");
                        } else {
                            eprintln!("[fail] port {port} ({svc_name}): already in use");
                            failures += 1;
                        }
                    }
                }
            }
            Err(err) => {
                eprintln!("[fail] {CONFIG_FILE_NAME}: {err}");
                failures += 1;
            }
        }
    } else {
        println!("[info] {CONFIG_FILE_NAME}: not present in current directory");
    }

    if failures > 0 {
        bail!("Doctor found {failures} issue(s).");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets;

    #[test]
    fn extracts_host_ports_from_config() {
        let mut cfg = Config::new("demo".to_string(), "dev".to_string(), true);
        cfg.services
            .push(presets::build_service("postgres", None, &[]).unwrap());
        cfg.services
            .push(presets::build_service("minio", None, &[]).unwrap());

        let ports = configured_host_ports(&cfg);
        assert_eq!(
            ports,
            vec![
                ("postgres".to_string(), 5432),
                ("minio".to_string(), 9000),
                ("minio".to_string(), 9001),
            ]
        );
    }
}
