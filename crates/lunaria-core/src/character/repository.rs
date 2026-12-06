use crate::character::model::Character;
use anyhow::Result;
use async_trait::async_trait;
use crate::character::dto::CreateCharacterDTO;

#[async_trait]
pub trait CharacterRepository: Send + Sync {
    async fn create(&self, character: Character) -> Result<()>;

    async fn list(&self) -> Result<Vec<Character>>;

    async fn exists_by_code(&self, code: &str) -> Result<bool>;
}
