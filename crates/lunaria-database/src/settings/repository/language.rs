use crate::LocalRepository;
use anyhow::Result;
use async_trait::async_trait;
use lunaria_core::settings::language::model::Language;
use lunaria_core::settings::language::repository::LanguageRepository;
use lunaria_di::{SourceKind, repository};

const LANGUAGE_KEY: &str = "language";

#[async_trait]
#[repository(key = SourceKind::Local)]
impl LanguageRepository for LocalRepository {
    async fn load(&self) -> Result<Option<Language>> {
        super::load_setting(self.databases.app_database(), LANGUAGE_KEY).await
    }

    async fn save(&self, language: Language) -> Result<()> {
        let value = serde_json::to_string(&language)?;

        super::save_setting(self.databases.app_database(), LANGUAGE_KEY, value).await
    }
}
