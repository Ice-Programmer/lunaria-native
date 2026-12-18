use anyhow::Result;
use clap::Subcommand;
use lunaria_core::project::ProjectService;
use lunaria_di::container::ServiceContainer;
use std::path::PathBuf;
use tabled::builder::Builder;
use tabled::settings::Style;

#[derive(Debug, Subcommand)]
pub enum ProjectCommand {
    #[command(about = "Create a new project")]
    Create {
        #[arg(long, help = "Project name")]
        name: String,

        #[arg(
            long,
            default_value = ".",
            help = "Parent directory for the new project"
        )]
        directory: PathBuf,
    },

    #[command(about = "List recently opened projects")]
    List,
}

impl ProjectCommand {
    pub async fn execute(self, container: &ServiceContainer) -> Result<()> {
        let service = container.service::<ProjectService>()?;

        match self {
            Self::Create { name, directory } => {
                let project = service.create(name, directory).await?;

                println!("Project created: {}", project.path().display());
            }

            Self::List => {
                let projects = service.list_recent().await?;

                let mut builder = Builder::default();

                builder.push_record(["Name", "Path"]);

                for project in projects {
                    builder.push_record([
                        project.name().to_owned(),
                        project.path().display().to_string(),
                    ]);
                }

                println!("{}", builder.build().with(Style::rounded()));
            }
        }

        Ok(())
    }
}
