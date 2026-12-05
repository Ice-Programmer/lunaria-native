use crate::project::model::Project;
use anyhow::Result;
use async_trait::async_trait;
use std::path::PathBuf;

#[async_trait]
pub trait ProjectRepository: Send + Sync {
    async fn create(&self, name: String, path: PathBuf) -> Result<Project>;

    async fn open(&self, path: PathBuf) -> Result<Project>;

    async fn list_recent(&self) -> Result<Vec<Project>>;
    
    async fn current_project(&self) -> Result<Project>;
}
