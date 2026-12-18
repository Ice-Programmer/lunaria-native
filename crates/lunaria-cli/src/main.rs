pub mod commands;

use crate::commands::Command;
use anyhow::Result;
use clap::Parser;
use lunaria_database::bootstrap::init_services;

#[derive(Debug, Parser)]
#[command(version, about = "Lunaria Command-Line Tool")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    let container = init_services().await?;

    cli.command.execute(&container).await
}
