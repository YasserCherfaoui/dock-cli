use anyhow::{bail, Result};
use std::collections::BTreeMap;

use crate::config::{sanitize_name, HealthcheckConfig, ServiceConfig};

pub const PRESET_NAMES: &[&str] = &[
    "postgres",
    "redis",
    "minio",
    "mailpit",
    "pgadmin",
    "fake-gcs",
    "meilisearch",
    "custom",
];

fn derive_custom_name(image: &str) -> String {
    let without_tag = image.split('@').next().unwrap_or(image);
    let repo = without_tag.split(':').next().unwrap_or(without_tag);
    let last_segment = repo.rsplit('/').next().unwrap_or("custom");
    sanitize_name(last_segment)
}

pub fn build_service(
    preset: &str,
    image_override: Option<&str>,
    ports_override: &[String],
) -> Result<ServiceConfig> {
    let normalized = preset.trim().to_ascii_lowercase();

    let mut svc = match normalized.as_str() {
        "postgres" => {
            let mut env = BTreeMap::new();
            env.insert("POSTGRES_USER".to_string(), "postgres".to_string());
            env.insert("POSTGRES_PASSWORD".to_string(), "postgres".to_string());
            env.insert("POSTGRES_DB".to_string(), "app".to_string());
            ServiceConfig {
                name: "postgres".to_string(),
                image: "postgres:16-alpine".to_string(),
                ports: vec!["5432:5432".to_string()],
                volumes: vec!["postgres_data:/var/lib/postgresql/data".to_string()],
                command: None,
                env,
                healthcheck: Some(HealthcheckConfig {
                    test: vec![
                        "CMD-SHELL".to_string(),
                        "pg_isready -U postgres".to_string(),
                    ],
                    interval: Some("5s".to_string()),
                    timeout: Some("5s".to_string()),
                    retries: Some(10),
                }),
                restart: Some("unless-stopped".to_string()),
            }
        }
        "redis" => ServiceConfig {
            name: "redis".to_string(),
            image: "redis:7-alpine".to_string(),
            ports: vec!["6379:6379".to_string()],
            volumes: vec!["redis_data:/data".to_string()],
            command: Some(vec![
                "redis-server".to_string(),
                "--appendonly".to_string(),
                "yes".to_string(),
            ]),
            env: BTreeMap::new(),
            healthcheck: Some(HealthcheckConfig {
                test: vec!["CMD".to_string(), "redis-cli".to_string(), "ping".to_string()],
                interval: Some("5s".to_string()),
                timeout: Some("3s".to_string()),
                retries: Some(10),
            }),
            restart: Some("unless-stopped".to_string()),
        },
        "minio" => {
            let mut env = BTreeMap::new();
            env.insert("MINIO_ROOT_USER".to_string(), "minioadmin".to_string());
            env.insert("MINIO_ROOT_PASSWORD".to_string(), "minioadmin".to_string());
            ServiceConfig {
                name: "minio".to_string(),
                image: "minio/minio:latest".to_string(),
                ports: vec!["9000:9000".to_string(), "9001:9001".to_string()],
                volumes: vec!["minio_data:/data".to_string()],
                command: Some(vec![
                    "server".to_string(),
                    "/data".to_string(),
                    "--console-address".to_string(),
                    ":9001".to_string(),
                ]),
                env,
                healthcheck: Some(HealthcheckConfig {
                    test: vec![
                        "CMD".to_string(),
                        "mc".to_string(),
                        "ready".to_string(),
                        "local".to_string(),
                    ],
                    interval: Some("10s".to_string()),
                    timeout: Some("5s".to_string()),
                    retries: Some(10),
                }),
                restart: Some("unless-stopped".to_string()),
            }
        }
        "mailpit" => ServiceConfig {
            name: "mailpit".to_string(),
            image: "axllent/mailpit:latest".to_string(),
            ports: vec!["1025:1025".to_string(), "8025:8025".to_string()],
            volumes: vec!["mailpit_data:/data".to_string()],
            command: None,
            env: BTreeMap::new(),
            healthcheck: Some(HealthcheckConfig {
                test: vec![
                    "CMD-SHELL".to_string(),
                    "wget -q --spider http://127.0.0.1:8025/livez || exit 1".to_string(),
                ],
                interval: Some("10s".to_string()),
                timeout: Some("5s".to_string()),
                retries: Some(6),
            }),
            restart: Some("unless-stopped".to_string()),
        },
        "pgadmin" => {
            let mut env = BTreeMap::new();
            env.insert(
                "PGADMIN_DEFAULT_EMAIL".to_string(),
                "admin@local.test".to_string(),
            );
            env.insert("PGADMIN_DEFAULT_PASSWORD".to_string(), "admin".to_string());
            ServiceConfig {
                name: "pgadmin".to_string(),
                image: "dpage/pgadmin4:latest".to_string(),
                ports: vec!["5050:80".to_string()],
                volumes: vec!["pgadmin_data:/var/lib/pgadmin".to_string()],
                command: None,
                env,
                healthcheck: Some(HealthcheckConfig {
                    test: vec![
                        "CMD-SHELL".to_string(),
                        "wget -q --spider http://127.0.0.1:80/misc/ping || exit 1".to_string(),
                    ],
                    interval: Some("10s".to_string()),
                    timeout: Some("5s".to_string()),
                    retries: Some(12),
                }),
                restart: Some("unless-stopped".to_string()),
            }
        }
        "fake-gcs" => ServiceConfig {
            name: "fake-gcs".to_string(),
            image: "fsouza/fake-gcs-server:latest".to_string(),
            ports: vec!["4443:4443".to_string()],
            volumes: vec!["fake_gcs_data:/data".to_string()],
            command: Some(vec![
                "-scheme".to_string(),
                "http".to_string(),
                "-port".to_string(),
                "4443".to_string(),
                "-data".to_string(),
                "/data".to_string(),
            ]),
            env: BTreeMap::new(),
            healthcheck: Some(HealthcheckConfig {
                test: vec![
                    "CMD-SHELL".to_string(),
                    "wget -q --spider http://127.0.0.1:4443/_internal/healthcheck || exit 1"
                        .to_string(),
                ],
                interval: Some("10s".to_string()),
                timeout: Some("5s".to_string()),
                retries: Some(6),
            }),
            restart: Some("unless-stopped".to_string()),
        },
        "meilisearch" => {
            let mut env = BTreeMap::new();
            env.insert("MEILI_NO_ANALYTICS".to_string(), "true".to_string());
            env.insert("MEILI_MASTER_KEY".to_string(), "dev-master-key".to_string());
            ServiceConfig {
                name: "meilisearch".to_string(),
                image: "getmeili/meilisearch:v1.11".to_string(),
                ports: vec!["7700:7700".to_string()],
                volumes: vec!["meilisearch_data:/meili_data".to_string()],
                command: None,
                env,
                healthcheck: Some(HealthcheckConfig {
                    test: vec![
                        "CMD-SHELL".to_string(),
                        "curl -fsS http://127.0.0.1:7700/health >/dev/null || exit 1".to_string(),
                    ],
                    interval: Some("10s".to_string()),
                    timeout: Some("5s".to_string()),
                    retries: Some(10),
                }),
                restart: Some("unless-stopped".to_string()),
            }
        }
        "custom" => {
            let img = image_override
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    anyhow::anyhow!("Preset 'custom' requires `--image <img:tag>`.")
                })?;
            ServiceConfig {
                name: derive_custom_name(img),
                image: img.to_string(),
                ports: Vec::new(),
                volumes: Vec::new(),
                command: None,
                env: BTreeMap::new(),
                healthcheck: None,
                restart: Some("unless-stopped".to_string()),
            }
        }
        other => {
            bail!(
                "Unknown service preset '{other}'. Available presets: {}",
                PRESET_NAMES.join(", ")
            );
        }
    };

    if let Some(img) = image_override {
        let trimmed = img.trim();
        if !trimmed.is_empty() {
            svc.image = trimmed.to_string();
        }
    }

    if !ports_override.is_empty() {
        svc.ports = ports_override.to_vec();
    }

    Ok(svc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_eight_presets_build_with_expected_defaults() {
        let expectations = [
            ("postgres", "postgres:16-alpine", vec!["5432:5432"]),
            ("redis", "redis:7-alpine", vec!["6379:6379"]),
            (
                "minio",
                "minio/minio:latest",
                vec!["9000:9000", "9001:9001"],
            ),
            (
                "mailpit",
                "axllent/mailpit:latest",
                vec!["1025:1025", "8025:8025"],
            ),
            ("pgadmin", "dpage/pgadmin4:latest", vec!["5050:80"]),
            ("fake-gcs", "fsouza/fake-gcs-server:latest", vec!["4443:4443"]),
            (
                "meilisearch",
                "getmeili/meilisearch:v1.11",
                vec!["7700:7700"],
            ),
        ];

        for (name, image, ports) in expectations {
            let svc = build_service(name, None, &[]).unwrap();
            assert_eq!(svc.name, name);
            assert_eq!(svc.image, image);
            assert_eq!(
                svc.ports,
                ports.into_iter().map(String::from).collect::<Vec<_>>()
            );
            assert!(!svc.volumes.is_empty(), "{name} should define a persistent volume");
            assert!(svc.healthcheck.is_some(), "{name} should define a healthcheck");
        }

        let custom = build_service("custom", Some("nats:2-alpine"), &["4222:4222".to_string()]).unwrap();
        assert_eq!(custom.name, "nats");
        assert_eq!(custom.image, "nats:2-alpine");
        assert_eq!(custom.ports, vec!["4222:4222"]);
    }

    #[test]
    fn custom_without_image_fails() {
        let err = build_service("custom", None, &[]).unwrap_err();
        assert!(err.to_string().contains("--image"));
    }

    #[test]
    fn overrides_apply_to_builtin_presets() {
        let svc = build_service(
            "postgres",
            Some("postgres:17-alpine"),
            &["5433:5432".to_string()],
        )
        .unwrap();
        assert_eq!(svc.image, "postgres:17-alpine");
        assert_eq!(svc.ports, vec!["5433:5432"]);
    }

    #[test]
    fn unknown_preset_returns_helpful_error() {
        let err = build_service("mongodb", None, &[]).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("Unknown service preset"));
        assert!(msg.contains("postgres"));
        assert!(msg.contains("custom"));
    }
}
