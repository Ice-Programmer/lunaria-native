use anyhow::{ensure, Result, bail};
use lunaria_i18n::i18n_text;

pub struct CrateCharacterDTO {
    pub character_name: String,
    pub character_code: String,
    pub description: String,
    pub character_avatar: Option<Vec<u8>>,
}

impl CrateCharacterDTO {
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
}
