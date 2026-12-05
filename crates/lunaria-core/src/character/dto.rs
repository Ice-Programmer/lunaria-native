use anyhow::{Result, bail};
use lunaria_i18n::{i18n_text, keys};

pub struct CreateCharacterDTO {
    pub character_name: String,
    pub character_code: String,
    pub description: String,
    pub character_avatar: Option<Vec<u8>>,
}

impl CreateCharacterDTO {
    pub fn new(
        character_name: String,
        character_code: String,
        description: String,
        character_avatar: Option<Vec<u8>>,
    ) -> Self {
        Self {
            character_name,
            character_code,
            description,
            character_avatar,
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.character_name.is_empty() {
            bail!(i18n_text!(
                keys::error::character::CHARACTER_NAME_EMPTY,
                "角色名称不能为空"
            ))
        }

        if self.character_code.is_empty() {
            bail!(i18n_text!(
                keys::error::character::CHARACTER_CODE_EMPTY,
                "角色 Code 不能为空"
            ))
        }

        Ok(())
    }
}
