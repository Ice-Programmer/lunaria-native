use crate::character::dto::CreateCharacterDTO;
use crate::character::model::Character;
use crate::character::repository::CharacterRepository;
use crate::image::dto::ImageDTO;
use crate::image::manager::ImageManager;
use anyhow::{Result, bail};
use lunaria_di::service;
use lunaria_i18n::{i18n_text, keys};
use std::sync::Arc;

#[derive(Clone)]
#[service]
pub struct CharacterService {
    repository: Arc<dyn CharacterRepository>,
    image_manager: ImageManager,
}

impl CharacterService {
    pub async fn list(&self) -> Result<Vec<Character>> {
        self.repository.list().await
    }

    pub async fn create_character(&self, dto: CreateCharacterDTO) -> Result<()> {
        dto.validate()?;

        if self.repository.exists_by_code(&dto.character_code).await? {
            bail!(i18n_text!(
                keys::error::character::CHARACTER_CODE_EXISTS,
                "角色 Code「%{code}」已存在",
                code = dto.character_code,
            ));
        }
        let mut character = Character {
            name: dto.character_name,
            code: dto.character_code,
            description: dto.description,
            avatar_path: None,
        };

        // 没有选择头像，直接保存角色
        let Some(image_bytes) = dto.character_avatar else {
            return self.repository.create(character).await;
        };

        let image_dto = ImageDTO::CharacterAvatar {
            character_code: character.code.clone(),
        };

        let image_info = self
            .image_manager
            .save_image(image_dto, image_bytes)
            .await?;
        character.avatar_path = Some(image_info.relative_path);

        if let Err(error) = self.repository.create(character).await {
            let _ = tokio::fs::remove_file(&image_info.absolute_path).await;
            return Err(error);
        }

        Ok(())
    }
}
