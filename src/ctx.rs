use serde::Deserialize;
use std::collections::BTreeMap;
use std::process::Command;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct CtxExport {
    pub project: String,
    pub env: String,
    #[serde(default)]
    pub config: BTreeMap<String, String>,
    #[serde(default)]
    pub secrets_available: Vec<String>,
}

/// Parses the JSON output produced by `ctx export --json`.
pub fn parse_export_json(raw: &str) -> Option<CtxExport> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    serde_json::from_str(trimmed).ok()
}

/// Best-effort call to `ctx export --json`. Returns `None` if `ctx` is not installed,
/// no `ctx.toml` is found, or the output cannot be parsed.
pub fn try_export() -> Option<CtxExport> {
    let output = Command::new("ctx")
        .args(["export", "--json"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    parse_export_json(&stdout)
}

/// Returns `Some(version_line)` if `ctx` is installed on PATH.
pub fn detect_version() -> Option<String> {
    let output = Command::new("ctx").arg("--version").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    let line = stdout.lines().next()?.trim();
    if line.is_empty() {
        None
    } else {
        Some(line.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_ctx_export_json() {
        let json = r#"{
            "project": "imex",
            "env": "staging",
            "config": {
                "LOG_LEVEL": "debug",
                "API_URL": "http://localhost:8080"
            },
            "secrets_available": ["DB_PASSWORD"]
        }"#;

        let parsed = parse_export_json(json).unwrap();
        assert_eq!(parsed.project, "imex");
        assert_eq!(parsed.env, "staging");
        assert_eq!(parsed.config.get("LOG_LEVEL").map(String::as_str), Some("debug"));
        assert_eq!(parsed.secrets_available, vec!["DB_PASSWORD"]);
    }

    #[test]
    fn returns_none_for_invalid_or_empty_ctx_json() {
        assert!(parse_export_json("").is_none());
        assert!(parse_export_json("   \n  ").is_none());
        assert!(parse_export_json("not valid json").is_none());
        assert!(parse_export_json(r#"{"missing":"fields"}"#).is_none());
    }
}
