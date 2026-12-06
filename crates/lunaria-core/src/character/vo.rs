use crate::character::model::Character;
use std::path::PathBuf;

#[derive(Clone)]
pub struct CharacterVO {
    pub character_name: String,
    pub character_code: String,
    pub description: String,
    pub character_avatar: Option<PathBuf>,
}

impl CharacterVO {
    pub fn from_character(model: Character, project_path: &PathBuf) -> Self {
        Self {
            character_name: model.name,
            character_code: model.code,
            description: model.description,
            character_avatar: model.avatar_path.map(|path| project_path.join(path)),
        }
    }
}
