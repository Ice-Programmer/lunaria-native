use crate::DatabaseManager;
use anyhow::{Context, Result};
use lunaria_di::SourceKind;
use lunaria_di::container::ServiceContainer;
use std::sync::Arc;

pub async fn init_services() -> Result<ServiceContainer> {
    // 获取本地应用数据地址
    let directory = dirs::data_local_dir()
        .context("Failed to locate the operating system application data directory")?
        .join("Lunaria");

    let databases = Arc::new(DatabaseManager::initialize(directory).await?);

    Ok(ServiceContainer::new(databases, SourceKind::Local))
}
