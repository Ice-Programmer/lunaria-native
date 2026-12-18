use crate::commands::project::ProjectCommand;
use anyhow::Result;
use clap::Subcommand;
use lunaria_di::container::ServiceContainer;

pub mod project;

#[derive(Debug, Subcommand)]
pub enum Command {
    #[command(subcommand, about = "Manage projects")]
    Project(ProjectCommand),
}

impl Command {
    pub async fn execute(self, container: &ServiceContainer) -> Result<()> {
        match self {
            Self::Project(command) => command.execute(container).await,
        }
    }
}
