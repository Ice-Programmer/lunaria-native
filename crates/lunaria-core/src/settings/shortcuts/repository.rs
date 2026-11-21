use crate::settings::shortcuts::model::ShortcutOverrides;
use anyhow::Result;
use async_trait::async_trait;

pub type ShortcutChange<'a> = Box<dyn FnOnce(&mut ShortcutOverrides) + Send + 'a>;

#[async_trait]
pub trait ShortcutRepository: Send + Sync {
    async fn load(&self) -> Result<ShortcutOverrides>;

    async fn update(&self, change: ShortcutChange<'_>) -> Result<ShortcutOverrides>;

    async fn save(&self, overrides: &ShortcutOverrides) -> Result<()>;
}
