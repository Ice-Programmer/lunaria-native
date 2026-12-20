use crate::character_sprite_set::model::CharacterSpriteSet;
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait CharacterSpriteSetRepository: Send + Sync {
    async fn list(&self, character_id: i64) -> Result<Vec<CharacterSpriteSet>>;
}
