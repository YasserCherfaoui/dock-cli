use clap::{Parser, Subcommand};
use clap_complete::Shell;

#[derive(Debug, Parser)]
#[command(
    name = "dock",
    version,
    about = "Fast, local-first Docker stack launcher powered by dock.toml"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Initialize a new ./dock.toml in the current directory
    Init {
        /// Override the project name
        #[arg(long)]
        name: Option<String>,
        /// Skip querying `ctx export --json`
        #[arg(long)]
        no_ctx: bool,
    },

    /// Add a service preset to ./dock.toml
    Add {
        /// Preset name (postgres, redis, minio, mailpit, pgadmin, fake-gcs, meilisearch, custom)
        service: String,
        /// Override the container image (required for `custom`)
        #[arg(long)]
        image: Option<String>,
        /// Override mapped port(s) in host:container format (repeatable)
        #[arg(long)]
        port: Vec<String>,
    },

    /// List all services configured in ./dock.toml with live status
    List,

    /// Start all or specified services from ./dock.toml
    Up {
        /// Optional list of service names to start
        services: Vec<String>,
    },

    /// Stop and remove the project stack (preserves volumes by default)
    Down {
        /// Also remove named persistent volumes (-v)
        #[arg(long)]
        volumes: bool,
    },

    /// Restart all or specified services in the active stack
    Restart {
        /// Optional list of service names to restart
        services: Vec<String>,
    },

    /// Show running state, health, and ports for stack containers
    Status {
        /// Emit structured JSON output
        #[arg(long)]
        json: bool,
    },

    /// View or stream logs for a service
    Logs {
        /// Service name from ./dock.toml
        service: String,
        /// Follow log output
        #[arg(short, long)]
        follow: bool,
        /// Number of lines to show from the end of the logs
        #[arg(long)]
        tail: Option<usize>,
    },

    /// Execute a command inside a running service container
    Exec {
        /// Service name from ./dock.toml
        service: String,
        /// Command and arguments to run (after `--`)
        #[arg(last = true, required = true)]
        cmd: Vec<String>,
    },

    /// Check docker, docker compose, host port conflicts, and optional ctx availability
    Doctor,

    /// Generate shell completion scripts
    Completions {
        /// Target shell (bash, zsh, fish, powershell)
        shell: Shell,
    },
}
