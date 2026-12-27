use crate::character::model::Character;
use anyhow::Result;
use async_trait::async_trait;
use crate::character::vo::CharacterVO;

#[async_trait]
pub trait CharacterRepository: Send + Sync {
    async fn create(&self, character: Character) -> Result<()>;

    async fn list(&self) -> Result<Vec<Character>>;

    async fn exists_by_code(&self, code: &str) -> Result<bool>;

    async fn find_by_id(&self, id: i64) -> Result<Option<Character>>;
}
