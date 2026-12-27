use crate::character::repository::CharacterRepository;
use crate::character_sprite_set::dto::CreateCharacterSpriteSetDTO;
use crate::character_sprite_set::model::CharacterSpriteSet;
use crate::character_sprite_set::repository::CharacterSpriteSetRepository;
use crate::character_sprite_set::vo::CharacterSpriteSetVO;
use anyhow::{Result, bail};
use lunaria_di::service;
use lunaria_i18n::{i18n_text, keys};
use std::sync::Arc;

#[derive(Clone)]
#[service]
pub struct CharacterSpriteSetService {
    repository: Arc<dyn CharacterSpriteSetRepository>,
    character_repository: Arc<dyn CharacterRepository>,
}

impl CharacterSpriteSetService {
    pub async fn list(&self, character_id: i64) -> Result<Vec<CharacterSpriteSetVO>> {
        let character_set_vo_list = self
            .repository
            .list_by_character_id(character_id)
            .await?
            .into_iter()
            .map(CharacterSpriteSetVO::from_model)
            .collect::<Vec<CharacterSpriteSetVO>>();

        Ok(character_set_vo_list)
    }

    pub async fn create(&self, dto: CreateCharacterSpriteSetDTO) -> Result<()> {
        // 校验参数
        dto.validate()?;

        // 判断是否有重名
        if self
            .repository
            .exists_by_code(dto.character_id, &dto.sprite_code)
            .await?
        {
            bail!(i18n_text!(
                keys::error::CODE_EXISTS,
                "Code「%{code}」已存在",
                code = dto.sprite_code,
            ));
        }

        // 判断角色是否存在
        if !self
            .character_repository
            .exists_by_id(dto.character_id)
            .await?
        {
            bail!(i18n_text!(keys::error::CHARACTER_NOT_FOUND, "角色不存在"));
        }

        let character_sprite_set = CharacterSpriteSet {
            id: crate::id_generator::next_id()?,
            character_id: dto.character_id,
            name: dto.sprite_name,
            code: dto.sprite_code,
        };

        // 保存 character_sprite_set
        self.repository.create(character_sprite_set).await
    }
}
