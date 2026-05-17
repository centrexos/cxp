use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "cxpkg")]
#[command(version = "0.1.0")]
#[command(about = "CentrexOS Unified Package Manager")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Install {
        package: String,
    },

    Remove {
        package: String,
    },

    Search {
        query: String,
    },

    Update,
}