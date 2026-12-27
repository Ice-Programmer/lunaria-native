use crate::character_sprite_set::model::CharacterSpriteSet;
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait CharacterSpriteSetRepository: Send + Sync {
    async fn create(&self, character_sprite_set: CharacterSpriteSet) -> Result<()>;

    async fn list_by_character_id(&self, character_id: i64) -> Result<Vec<CharacterSpriteSet>>;

    async fn list(&self) -> Result<Vec<CharacterSpriteSet>>;

    async fn exists_by_code(&self, character_id: i64, code: &str) -> Result<bool>;
}
