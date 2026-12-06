use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use crate::app_database::AppDatabase;
use crate::project::database::ProjectDatabase;
use anyhow::{Context, Result};
use lunaria_core::project::Project;
use tokio::sync::RwLock;

pub struct CurretProject {
    project: Project,
    database: Arc<ProjectDatabase>,
}

pub struct DatabaseManager {
    app_database: AppDatabase,
    current_project: RwLock<Option<CurretProject>>,
}

impl DatabaseManager {
    pub async fn initialize(app_data_directory: impl AsRef<Path>) -> Result<Self> {
        let app_database = AppDatabase::open_or_create(app_data_directory.as_ref()).await?;

        Ok(Self {
            app_database,
            current_project: RwLock::new(None),
        })
    }

    pub async fn current_project_directory(&self) -> Option<PathBuf> {
        self.current_project
            .read()
            .await
            .as_ref()
            .map(|project| project.database.directory().to_path_buf())
    }

    pub(crate) fn app_database(&self) -> &sea_orm::DatabaseConnection {
        self.app_database.connection()
    }

    pub(crate) async fn set_current_project(
        &self,
        project: Project,
        project_database: ProjectDatabase,
    ) {
        *self.current_project.write().await = Some(CurretProject {
            project,
            database: Arc::new(project_database),
        });
    }

    pub(crate) async fn current_project_database(&self) -> Result<Arc<ProjectDatabase>> {
        self.current_project
            .read()
            .await
            .as_ref()
            .map(|current_project| Arc::clone(&current_project.database))
            .context("no project is open")
    }

    pub(crate) async fn current_project(&self) -> Result<Project> {
        self.current_project
            .read()
            .await
            .as_ref()
            .map(|current| current.project.clone())
            .context("no project is open")
    }
}
