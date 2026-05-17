mod cli;
mod config;
mod package;
mod resolver;
mod backend;
mod commands;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Install { package } => {
            commands::install::run(&package)?;
        }

        Commands::Remove { package } => {
            commands::remove::run(&package)?;
        }

        Commands::Search { query } => {
            commands::search::run(&query)?;
        }

        Commands::Update => {
            commands::update::run()?;
        }
    }

    Ok(())
}