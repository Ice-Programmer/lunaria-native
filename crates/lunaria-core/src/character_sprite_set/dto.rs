use crate::validator::Validator;
use lunaria_i18n::keys;
use lunaria_macros::Validate;

#[derive(Validate)]
pub struct CreateCharacterSpriteSetDTO {
    #[validate(
        label = keys::editor::character_page::create_sprite_set_window::SET_NAME,
        not_blank,
    )]
    pub sprite_name: String,

    #[validate(
        label = keys::editor::character_page::create_sprite_set_window::SET_CODE,
        not_blank,
        length(max = 64),
        custom(validator = Validator::code, message = keys::error::INVALID_CODE)
    )]
    pub sprite_code: String,
}

impl CreateCharacterSpriteSetDTO {
    pub fn new(sprite_name: String, sprite_code: String) -> Self {
        Self {
            sprite_name,
            sprite_code,
        }
    }
}
