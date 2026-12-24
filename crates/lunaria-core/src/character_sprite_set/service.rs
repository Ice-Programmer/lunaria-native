use crate::character_sprite_set::repository::CharacterSpriteSetRepository;
use crate::character_sprite_set::vo::CharacterSpriteSetVO;
use anyhow::Result;
use lunaria_di::service;
use std::sync::Arc;

#[derive(Clone)]
#[service]
pub struct CharacterSpriteSetService {
    repository: Arc<dyn CharacterSpriteSetRepository>,
}

impl CharacterSpriteSetService {
    pub async fn list_character_sprite_set(
        &self,
        character_id: i64,
    ) -> Result<Vec<CharacterSpriteSetVO>> {
        let character_set_vo_list = self
            .repository
            .list_by_character_id(character_id)
            .await?
            .into_iter()
            .map(CharacterSpriteSetVO::from_model)
            .collect::<Vec<CharacterSpriteSetVO>>();

        Ok(character_set_vo_list)
    }
}
