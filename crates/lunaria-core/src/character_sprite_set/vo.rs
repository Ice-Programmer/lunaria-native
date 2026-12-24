use crate::character_sprite_set::model::CharacterSpriteSet;

#[derive(Clone)]
pub struct CharacterSpriteSetVO {
    pub id: i64,
    pub character_id: i64,
    pub set_name: String,
    pub set_code: String,
}

impl CharacterSpriteSetVO {
    pub fn from_model(model: CharacterSpriteSet) -> Self {
        Self {
            id: model.id,
            character_id: model.character_id,
            set_name: model.name.clone(),
            set_code: model.code.clone(),
        }
    }
}
