use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct Publisher {
    #[serde(rename = "PublishedPort", default)]
    pub published_port: Option<u16>,
    #[serde(rename = "TargetPort", default)]
    pub target_port: Option<u16>,
    #[serde(rename = "Protocol", default)]
    pub protocol: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct ContainerStatus {
    #[serde(rename = "Service", default)]
    pub service: String,
    #[serde(rename = "Name", default)]
    pub name: String,
    #[serde(rename = "State", default)]
    pub state: String,
    #[serde(rename = "Health", default)]
    pub health: String,
    #[serde(rename = "Ports", default)]
    pub ports: String,
    #[serde(rename = "Publishers", default)]
    pub publishers: Vec<Publisher>,
}

impl ContainerStatus {
    pub fn display_health(&self) -> &str {
        if self.health.is_empty() {
            "-"
        } else {
            &self.health
        }
    }

    pub fn display_ports(&self) -> String {
        if !self.publishers.is_empty() {
            let formatted = self
                .publishers
                .iter()
                .filter_map(|p| {
                    let target = p.target_port?;
                    match p.published_port {
                        Some(pub_port) if pub_port > 0 => Some(format!("{pub_port}->{target}")),
                        _ => None,
                    }
                })
                .collect::<Vec<_>>();
            if !formatted.is_empty() {
                return formatted.join(", ");
            }
        }
        if self.ports.is_empty() {
            "-".to_string()
        } else {
            self.ports.clone()
        }
    }
}

/// Parses `docker compose ps --format json`, handling both JSON arrays and NDJSON streams.
pub fn parse_compose_ps_json(raw: &str) -> Result<Vec<ContainerStatus>> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    if trimmed.starts_with('[') {
        return serde_json::from_str(trimmed)
            .context("Failed to parse JSON array from `docker compose ps --format json`");
    }

    let mut items = Vec::new();
    for line in trimmed.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let item: ContainerStatus = serde_json::from_str(line)
            .with_context(|| format!("Failed to parse container status line: {line}"))?;
        items.push(item);
    }
    Ok(items)
}

pub fn compose_command(project: &str, compose_file: &Path) -> Command {
    let mut cmd = Command::new("docker");
    cmd.args(["compose", "-p", project, "-f"])
        .arg(compose_file);
    cmd
}

pub fn run_inherited(cmd: &mut Command, context_msg: &str) -> Result<ExitStatus> {
    cmd.stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .with_context(|| context_msg.to_string())
}

pub fn ensure_success(status: ExitStatus, action: &str) -> Result<()> {
    if status.success() {
        Ok(())
    } else {
        match status.code() {
            Some(code) => bail!("{action} failed with exit code {code}"),
            None => bail!("{action} terminated by signal"),
        }
    }
}

pub fn compose_ps(project: &str, compose_file: Option<&Path>) -> Result<Vec<ContainerStatus>> {
    let mut cmd = Command::new("docker");
    cmd.args(["compose", "-p", project]);
    if let Some(file) = compose_file {
        cmd.arg("-f").arg(file);
    }
    cmd.args(["ps", "--format", "json"]);

    let output = cmd
        .output()
        .context("Failed to run `docker compose ps --format json`")?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!(
            "`docker compose ps` failed: {}",
            stderr.trim()
        );
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_compose_ps_json(&stdout)
}

pub fn status_map(project: &str) -> BTreeMap<String, String> {
    let Ok(items) = compose_ps(project, None) else {
        return BTreeMap::new();
    };
    items
        .into_iter()
        .map(|item| (item.service, item.state))
        .collect()
}

pub fn check_docker_version() -> Result<String> {
    let output = Command::new("docker")
        .arg("--version")
        .output()
        .context("`docker` executable not found on PATH")?;
    if !output.status.success() {
        bail!("`docker --version` failed");
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn check_docker_daemon() -> Result<String> {
    let output = Command::new("docker")
        .args(["info", "--format", "{{.ServerVersion}}"])
        .output()
        .context("Failed to contact Docker daemon")?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("Docker daemon is not reachable: {}", stderr.trim());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn check_compose_version() -> Result<String> {
    let output = Command::new("docker")
        .args(["compose", "version", "--short"])
        .output()
        .context("Failed to run `docker compose version`")?;
    if !output.status.success() {
        bail!("`docker compose` plugin is not available");
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_compose_ps_ndjson() {
        let raw = r#"{"Service":"postgres","Name":"demo-postgres-1","State":"running","Health":"healthy","Publishers":[{"PublishedPort":5432,"TargetPort":5432,"Protocol":"tcp"}]}
{"Service":"redis","Name":"demo-redis-1","State":"running","Health":"","Ports":"0.0.0.0:6379->6379/tcp"}"#;

        let items = parse_compose_ps_json(raw).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].service, "postgres");
        assert_eq!(items[0].display_health(), "healthy");
        assert_eq!(items[0].display_ports(), "5432->5432");
        assert_eq!(items[1].service, "redis");
        assert_eq!(items[1].display_health(), "-");
        assert_eq!(items[1].display_ports(), "0.0.0.0:6379->6379/tcp");
    }

    #[test]
    fn parses_compose_ps_json_array_and_empty() {
        assert!(parse_compose_ps_json("").unwrap().is_empty());
        let raw = r#"[{"Service":"minio","State":"exited","Health":""}]"#;
        let items = parse_compose_ps_json(raw).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].service, "minio");
        assert_eq!(items[0].state, "exited");
    }
}
