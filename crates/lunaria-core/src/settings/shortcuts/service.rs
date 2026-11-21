use crate::settings::shortcuts::catalog;
use crate::settings::shortcuts::model::{
    Shortcut, ShortcutAction, ShortcutItem, ShortcutOverrides,
};
use crate::settings::shortcuts::repository::ShortcutRepository;
use anyhow::Result;
use lunaria_di::service;
use std::sync::Arc;

#[service]
pub struct ShortcutService {
    repository: Arc<dyn ShortcutRepository>,
}

impl ShortcutService {
    pub fn new(repository: Arc<dyn ShortcutRepository>) -> Self {
        Self { repository }
    }

    pub async fn reset_all(&self) -> Result<(ShortcutOverrides, Vec<ShortcutItem>)> {
        let mut previous = ShortcutOverrides::new();
        let defaults = self
            .repository
            .update(Box::new(|overrides| {
                previous = std::mem::take(overrides);
            }))
            .await?;
        Ok((previous, Self::items(&defaults)))
    }

    pub async fn restore(&self, previous: &ShortcutOverrides) -> Result<Vec<ShortcutItem>> {
        self.repository.save(previous).await?;
        Ok(Self::items(previous))
    }

    pub async fn list(&self) -> Result<Vec<ShortcutItem>> {
        let overrides = self.repository.load().await?;
        Ok(Self::items(&overrides))
    }

    fn items(overrides: &ShortcutOverrides) -> Vec<ShortcutItem> {
        catalog::default_shortcuts()
            .into_iter()
            .map(|definition| ShortcutItem {
                custom: overrides
                    .get(&definition.action)
                    .cloned()
                    .unwrap_or_else(|| Some(definition.defaults.clone())),
                definition,
            })
            .collect()
    }

    pub async fn get(&self, action: ShortcutAction) -> Result<Option<Vec<Shortcut>>> {
        let overrides = self.repository.load().await?;

        Ok(overrides.get(&action).cloned().unwrap_or_else(|| {
            catalog::default_shortcuts()
                .into_iter()
                .find(|definition| definition.action == action)
                .map(|definition| definition.defaults)
        }))
    }

    pub async fn set(
        &self,
        action: ShortcutAction,
        shortcuts: Vec<Shortcut>,
    ) -> Result<Vec<ShortcutItem>> {
        let is_default = catalog::default_shortcuts()
            .into_iter()
            .any(|definition| definition.action == action && definition.defaults == shortcuts);

        let overrides = self
            .repository
            .update(Box::new(move |overrides| {
                if shortcuts.is_empty() {
                    overrides.insert(action, None);
                } else if is_default {
                    overrides.remove(&action);
                } else {
                    overrides.insert(action, Some(shortcuts));
                }
            }))
            .await?;
        Ok(Self::items(&overrides))
    }

    pub async fn remove_shortcut(&self, action: ShortcutAction, shortcut: &Shortcut) -> Result<()> {
        let defaults = catalog::default_shortcuts()
            .into_iter()
            .find(|definition| definition.action == action)
            .map(|definition| definition.defaults);

        self.update(move |overrides| {
            // 获取当前生效的 shortcuts
            let mut shortcuts = match overrides.get(&action) {
                Some(Some(shortcuts)) => shortcuts.clone(),
                Some(None) => return,
                None => match &defaults {
                    Some(shortcuts) => shortcuts.clone(),
                    None => return,
                },
            };

            let previous_len = shortcuts.len();
            shortcuts.retain(|item| item != shortcut);
            if shortcuts.len() == previous_len {
                return;
            }

            if shortcuts.is_empty() {
                overrides.insert(action, None);
            } else if defaults.as_ref() == Some(&shortcuts) {
                overrides.remove(&action);
            } else {
                overrides.insert(action, Some(shortcuts));
            }
        })
        .await
    }

    pub async fn disable(&self, action: ShortcutAction) -> Result<()> {
        self.update(move |overrides| {
            overrides.insert(action, None);
        })
        .await
    }

    pub async fn reset(&self, action: ShortcutAction) -> Result<()> {
        self.update(move |overrides| {
            overrides.remove(&action);
        })
        .await
    }

    async fn update(&self, change: impl FnOnce(&mut ShortcutOverrides) + Send) -> Result<()> {
        self.repository.update(Box::new(change)).await?;
        Ok(())
    }
}
