use crate::project::model::Project;
use crate::project::repository::ProjectRepository;
use crate::project::validator::ProjectValidator;
use anyhow::Result;
use lunaria_di::service;
use std::path::PathBuf;
use std::sync::Arc;

#[service]
#[derive(Clone)]
pub struct ProjectService {
    repository: Arc<dyn ProjectRepository>,
}

impl ProjectService {
    pub fn new(repository: Arc<dyn ProjectRepository>) -> Self {
        Self { repository }
    }

    pub async fn create(&self, name: String, path: PathBuf) -> Result<Project> {
        let name = name.trim().to_owned();

        ProjectValidator::validate_name(&name)?;
        ProjectValidator::validate_path(&path)?;

        self.repository.create(name, path).await
    }

    pub async fn list_recent(&self) -> Result<Vec<Project>> {
        self.repository.list_recent().await
    }

    pub async fn open(&self, path: PathBuf) -> Result<Project> {
        self.repository.open(path).await
    }

    pub async fn current_project(&self) -> Result<Project> {
        self.repository.current_project().await
    }
}
