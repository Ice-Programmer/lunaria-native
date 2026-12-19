use crate::LocalRepository;
use anyhow::Result;
use async_trait::async_trait;
use lunaria_core::settings::shortcuts::model::ShortcutOverrides;
use lunaria_core::settings::shortcuts::repository::{ShortcutChange, ShortcutRepository};
use lunaria_di::{SourceKind, repository};
use sea_orm::TransactionTrait;

const SHORTCUTS_KEY: &str = "shortcuts";

#[async_trait]
#[repository(key = SourceKind::Local)]
impl ShortcutRepository for LocalRepository {
    async fn load(&self) -> Result<ShortcutOverrides> {
        let overrides =
            super::load_setting::<ShortcutOverrides>(self.databases.app_database(), SHORTCUTS_KEY)
                .await?;

        Ok(overrides.unwrap_or_default())
    }

    async fn update(&self, change: ShortcutChange<'_>) -> Result<ShortcutOverrides> {
        let tx = self.databases.app_database().begin().await?;
        let mut overrides = super::load_setting(&tx, SHORTCUTS_KEY)
            .await?
            .unwrap_or_default();
        change(&mut overrides);
        super::save_setting(&tx, SHORTCUTS_KEY, serde_json::to_string(&overrides)?).await?;
        tx.commit().await?;
        Ok(overrides)
    }

    async fn save(&self, overrides: &ShortcutOverrides) -> Result<()> {
        let value = serde_json::to_string(overrides)?;

        super::save_setting(self.databases.app_database(), SHORTCUTS_KEY, value).await
    }
}
