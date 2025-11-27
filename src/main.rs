//! QuickFile CLI binary entry point.

use clap::Parser;

mod auth;
mod cli;
mod client;
mod error;
mod pagination;
mod requests;
mod types;

use cli::Cli;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    if let Err(e) = cli.run().await {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
