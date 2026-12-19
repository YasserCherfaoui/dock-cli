# `dock`

A fast, tiny, 100% local, cross-platform (macOS, Linux, Windows) Rust CLI wrapper around `docker` and `docker compose`. Manage local backing services for multi-repo projects using a single `./dock.toml` file—no scattered `docker-compose.yml` files across repos.

Documentation & specifications: [`YasserCherfaoui/dock-docs`](https://github.com/YasserCherfaoui/dock-docs)

## Commands

```bash
dock init [--name <project>] [--no-ctx]
dock add <service> [--image <img:tag>] [--port <host:container>]
dock list
dock up [service...]
dock down [--volumes]
dock restart [service...]
dock status [--json]
dock logs <service> [--follow] [--tail <n>]
dock exec <service> -- <cmd> [args...]
dock doctor
dock completions <bash|zsh|fish|powershell>
```

## Built-In Presets

| Preset | Default Image | Default Ports |
| --- | --- | --- |
| `postgres` | `postgres:16-alpine` | `5432:5432` |
| `redis` | `redis:7-alpine` | `6379:6379` |
| `minio` | `minio/minio:latest` | `9000:9000`, `9001:9001` |
| `mailpit` | `axllent/mailpit:latest` | `1025:1025`, `8025:8025` |
| `pgadmin` | `dpage/pgadmin4:latest` | `5050:80` |
| `fake-gcs` | `fsouza/fake-gcs-server:latest` | `4443:4443` |
| `meilisearch` | `getmeili/meilisearch:v1.11` | `7700:7700` |
| `custom` | *(requires `--image`)* | *(optional `--port`)* |

## Optional `ctx` Integration

When [`ctx`](https://github.com/YasserCherfaoui/ctx-cli) is installed and a `ctx.toml` is present, `dock init` auto-populates `project` and `env` from `ctx export --json`, and `dock up` passes non-secret `config` variables to `docker compose`. If `ctx` is absent, `dock` falls back gracefully.

## Build from Source

```bash
cargo build --release --locked
```

## License

MIT
