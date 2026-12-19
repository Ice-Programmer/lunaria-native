use crate::DatabaseManager;
use std::sync::Arc;

pub struct LocalRepository {
    pub(crate) databases: Arc<DatabaseManager>,
}

impl LocalRepository {
    pub fn new(databases: Arc<DatabaseManager>) -> Arc<Self> {
        Arc::new(Self { databases })
    }
}
