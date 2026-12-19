use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const CONFIG_FILE_NAME: &str = "dock.toml";

fn default_env() -> String {
    "dev".to_string()
}

fn default_use_ctx() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HealthcheckConfig {
    pub test: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interval: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retries: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ServiceConfig {
    pub name: String,
    pub image: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ports: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub volumes: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub healthcheck: Option<HealthcheckConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restart: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    pub project: String,
    #[serde(default = "default_env")]
    pub env: String,
    #[serde(default = "default_use_ctx")]
    pub use_ctx: bool,
    #[serde(default)]
    pub services: Vec<ServiceConfig>,
}

impl Config {
    pub fn new(project: String, env: String, use_ctx: bool) -> Self {
        Self {
            project,
            env,
            use_ctx,
            services: Vec::new(),
        }
    }

    pub fn has_service(&self, name: &str) -> bool {
        self.services.iter().any(|s| s.name == name)
    }

    pub fn validate_services(&self, requested: &[String]) -> Result<()> {
        for name in requested {
            if !self.has_service(name) {
                let available = self
                    .services
                    .iter()
                    .map(|s| s.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                if available.is_empty() {
                    bail!("Service '{name}' not found (no services configured in {CONFIG_FILE_NAME}).");
                }
                bail!("Service '{name}' not found in {CONFIG_FILE_NAME}. Configured services: {available}");
            }
        }
        Ok(())
    }

    pub fn to_toml_string(&self) -> Result<String> {
        toml::to_string_pretty(self).context("Failed to serialize dock configuration to TOML")
    }

    pub fn from_toml_str(input: &str) -> Result<Self> {
        toml::from_str(input).context("Failed to parse dock.toml")
    }
}

/// Sanitizes an arbitrary string into a valid Docker Compose project/service name.
pub fn sanitize_name(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() || lower == '-' || lower == '_' {
            out.push(lower);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches(|c| c == '-' || c == '_').to_string();
    if trimmed.is_empty() {
        "app".to_string()
    } else {
        trimmed
    }
}

/// Extracts host port numbers from port mapping strings (e.g. `"5432:5432"`, `"127.0.0.1:8080:80"`).
pub fn parse_host_port(mapping: &str) -> Option<u16> {
    let without_proto = mapping.split('/').next()?;
    let parts: Vec<&str> = without_proto.split(':').collect();
    let host_part = match parts.len() {
        2 => parts[0],
        3 => parts[1],
        _ => return None,
    };
    host_part.trim().parse::<u16>().ok()
}

pub fn config_path(dir: &Path) -> PathBuf {
    dir.join(CONFIG_FILE_NAME)
}

pub fn load_from_dir(dir: &Path) -> Result<(Config, PathBuf)> {
    let path = config_path(dir);
    if !path.exists() {
        bail!(
            "No {CONFIG_FILE_NAME} found in {}. Run `dock init` first.",
            dir.display()
        );
    }
    let raw = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read {}", path.display()))?;
    let cfg = Config::from_toml_str(&raw)
        .with_context(|| format!("Invalid configuration in {}", path.display()))?;
    Ok((cfg, path))
}

pub fn save_to_path(cfg: &Config, path: &Path) -> Result<()> {
    let content = cfg.to_toml_string()?;
    fs::write(path, content).with_context(|| format!("Failed to write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets;

    #[test]
    fn roundtrip_toml_serialization() {
        let mut cfg = Config::new("demo-app".to_string(), "dev".to_string(), true);
        cfg.services
            .push(presets::build_service("postgres", None, &[]).unwrap());
        cfg.services
            .push(presets::build_service("redis", None, &[]).unwrap());

        let toml_str = cfg.to_toml_string().unwrap();
        let parsed = Config::from_toml_str(&toml_str).unwrap();
        assert_eq!(parsed, cfg);
    }

    #[test]
    fn defaults_applied_for_minimal_toml() {
        let minimal = "project = \"mini\"\n";
        let cfg = Config::from_toml_str(minimal).unwrap();
        assert_eq!(cfg.project, "mini");
        assert_eq!(cfg.env, "dev");
        assert!(cfg.use_ctx);
        assert!(cfg.services.is_empty());
    }

    #[test]
    fn sanitize_name_produces_compose_safe_identifier() {
        assert_eq!(sanitize_name("My App!"), "my-app");
        assert_eq!(sanitize_name("___"), "app");
        assert_eq!(sanitize_name("imex_dev-1"), "imex_dev-1");
    }

    #[test]
    fn parse_host_port_handles_common_formats() {
        assert_eq!(parse_host_port("5432:5432"), Some(5432));
        assert_eq!(parse_host_port("127.0.0.1:8080:80"), Some(8080));
        assert_eq!(parse_host_port("6379:6379/tcp"), Some(6379));
        assert_eq!(parse_host_port("invalid"), None);
    }

    #[test]
    fn validate_services_reports_missing_name() {
        let mut cfg = Config::new("demo".to_string(), "dev".to_string(), true);
        cfg.services
            .push(presets::build_service("redis", None, &[]).unwrap());

        assert!(cfg.validate_services(&["redis".to_string()]).is_ok());
        assert!(cfg.validate_services(&["postgres".to_string()]).is_err());
    }
}
