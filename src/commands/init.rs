use anyhow::{bail, Context, Result};
use std::env;
use std::path::Path;

use crate::config::{self, sanitize_name, Config, CONFIG_FILE_NAME};
use crate::ctx::{self, CtxExport};

pub fn init_in_dir(
    dir: &Path,
    name: Option<&str>,
    no_ctx: bool,
    ctx_export: Option<&CtxExport>,
) -> Result<(Config, bool)> {
    let target = config::config_path(dir);
    if target.exists() {
        bail!(
            "{CONFIG_FILE_NAME} already exists at {}. Refusing to overwrite.",
            target.display()
        );
    }

    let used_ctx = !no_ctx && ctx_export.is_some();

    let project_raw = name
        .map(str::to_string)
        .or_else(|| {
            if no_ctx {
                None
            } else {
                ctx_export.map(|c| c.project.clone())
            }
        })
        .or_else(|| {
            dir.file_name()
                .and_then(|s| s.to_str())
                .map(str::to_string)
        })
        .unwrap_or_else(|| "app".to_string());

    let env_name = if no_ctx {
        "dev".to_string()
    } else {
        ctx_export
            .map(|c| c.env.clone())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "dev".to_string())
    };

    let cfg = Config::new(sanitize_name(&project_raw), env_name, !no_ctx);
    config::save_to_path(&cfg, &target)?;
    Ok((cfg, used_ctx))
}

pub fn run(name: Option<String>, no_ctx: bool) -> Result<()> {
    let cwd = env::current_dir().context("Failed to determine current directory")?;
    let ctx_data = if no_ctx { None } else { ctx::try_export() };
    let (cfg, used_ctx) = init_in_dir(&cwd, name.as_deref(), no_ctx, ctx_data.as_ref())?;

    if used_ctx {
        println!(
            "Created {CONFIG_FILE_NAME} (project: {}, env: {}, synced from ctx).",
            cfg.project, cfg.env
        );
    } else {
        println!(
            "Created {CONFIG_FILE_NAME} (project: {}, env: {}).",
            cfg.project, cfg.env
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("dock-init-{label}-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn init_uses_ctx_metadata_and_refuses_overwrite() {
        let dir = temp_dir("ctx");
        let export = CtxExport {
            project: "My Project".to_string(),
            env: "staging".to_string(),
            config: BTreeMap::new(),
            secrets_available: vec![],
        };

        let (cfg, used_ctx) = init_in_dir(&dir, None, false, Some(&export)).unwrap();
        assert!(used_ctx);
        assert_eq!(cfg.project, "my-project");
        assert_eq!(cfg.env, "staging");
        assert!(cfg.use_ctx);

        let err = init_in_dir(&dir, Some("other"), true, None).unwrap_err();
        assert!(err.to_string().contains("already exists"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn init_with_no_ctx_ignores_ctx_export() {
        let dir = temp_dir("noctx");
        let export = CtxExport {
            project: "ignored".to_string(),
            env: "prod".to_string(),
            config: BTreeMap::new(),
            secrets_available: vec![],
        };

        let (cfg, used_ctx) = init_in_dir(&dir, Some("LocalApp"), true, Some(&export)).unwrap();
        assert!(!used_ctx);
        assert_eq!(cfg.project, "localapp");
        assert_eq!(cfg.env, "dev");
        assert!(!cfg.use_ctx);

        let _ = fs::remove_dir_all(&dir);
    }
}
