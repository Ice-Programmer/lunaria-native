use crate::character::dto::CreateCharacterDTO;
use crate::character::model::Character;
use crate::character::repository::CharacterRepository;
use crate::character::vo::{CharacterSummary, CharacterVO};
use crate::character_sprite_set::repository::CharacterSpriteSetRepository;
use crate::image::dto::ImageDTO;
use crate::image::manager::ImageManager;
use crate::project::ProjectService;
use anyhow::{Result, bail};
use lunaria_di::service;
use lunaria_i18n::{i18n_text, keys};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone)]
#[service]
pub struct CharacterService {
    repository: Arc<dyn CharacterRepository>,
    character_sprite_set_repository: Arc<dyn CharacterSpriteSetRepository>,
    project_service: ProjectService,
    image_manager: ImageManager,
}

impl CharacterService {
    pub async fn list(&self) -> Result<Vec<CharacterVO>> {
        let current_project = self.project_service.current_project().await?;

        let character_list = self.repository.list().await?;

        // 获取 sprite map: character_id -> sprite_num
        let character_sprite_map = self
            .character_sprite_set_repository
            .list()
            .await?
            .into_iter()
            .fold(HashMap::<i64, usize>::new(), |mut map, sprite| {
                *map.entry(sprite.character_id).or_default() += 1;
                map
            });

        let character_vo_list = character_list
            .into_iter()
            .map(|character| {
                let sprite_num = character_sprite_map
                    .get(&character.id)
                    .copied()
                    .unwrap_or(0);

                let summary = CharacterSummary { sprite_num };

                CharacterVO::from_character(character, current_project.path(), summary)
            })
            .collect::<Vec<CharacterVO>>();

        Ok(character_vo_list)
    }

    pub async fn create_character(&self, dto: CreateCharacterDTO) -> Result<()> {
        dto.validate()?;

        if self.repository.exists_by_code(&dto.character_code).await? {
            bail!(i18n_text!(
                keys::error::CODE_EXISTS,
                "Code「%{code}」已存在",
                code = dto.character_code,
            ));
        }
        let mut character = Character {
            id: crate::id_generator::next_id()?,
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

    pub async fn find_by_id(&self, id: i64) -> Result<Option<CharacterVO>> {
        let Some(character) = self.repository.find_by_id(id).await? else {
            return Ok(None);
        };

        let current_project = self.project_service.current_project().await?;

        let sprite_num = self
            .character_sprite_set_repository
            .list_by_character_id(character.id)
            .await?
            .len();

        let character_summary = CharacterSummary { sprite_num };

        let character_vo =
            CharacterVO::from_character(character, current_project.path(), character_summary);

        Ok(Some(character_vo))
    }
}
