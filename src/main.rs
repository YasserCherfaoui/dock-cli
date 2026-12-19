mod cli;
mod commands;
mod compose;
mod config;
mod ctx;
mod docker;
mod presets;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {err:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init { name, no_ctx } => commands::init::run(name, no_ctx),
        Commands::Add {
            service,
            image,
            port,
        } => commands::add::run(&service, image.as_deref(), &port),
        Commands::List => commands::list::run(),
        Commands::Up { services } => commands::up::run(&services),
        Commands::Down { volumes } => commands::down::run(volumes),
        Commands::Restart { services } => commands::restart::run(&services),
        Commands::Status { json } => commands::status::run(json),
        Commands::Logs {
            service,
            follow,
            tail,
        } => commands::logs::run(&service, follow, tail),
        Commands::Exec { service, cmd } => commands::exec::run(&service, &cmd),
        Commands::Doctor => commands::doctor::run(),
        Commands::Completions { shell } => commands::completions::run(shell),
    }
}
