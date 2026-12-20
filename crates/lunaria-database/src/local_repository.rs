use crate::DatabaseManager;
use crate::project::database::ProjectDatabase;
use anyhow::Result;
use std::sync::Arc;

pub struct LocalRepository {
    pub(crate) databases: Arc<DatabaseManager>,
}

impl LocalRepository {
    pub fn new(databases: Arc<DatabaseManager>) -> Arc<Self> {
        Arc::new(Self { databases })
    }

    pub(crate) async fn project_db(&self) -> Result<Arc<ProjectDatabase>> {
        self.databases.current_project_database().await
    }
}
