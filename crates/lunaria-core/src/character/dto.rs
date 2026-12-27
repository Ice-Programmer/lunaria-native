use crate::validator::Validator;
use lunaria_i18n::keys;
use lunaria_macros::Validate;

#[derive(Validate)]
pub struct CreateCharacterDTO {
    #[validate(
        label = keys::editor::character_page::CHARACTER_NAME,
        not_blank,
    )]
    pub character_name: String,

    #[validate(
        label = keys::editor::character_page::CHARACTER_CODE,
        not_blank,
        length(max = 64),
        custom(validator = Validator::code, message = keys::error::INVALID_CODE)
    )]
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
}
