use crate::character::model::Character;
use std::path::PathBuf;

#[derive(Clone)]
pub struct CharacterVO {
    pub id: i64,
    pub character_name: String,
    pub character_code: String,
    pub description: String,
    pub character_avatar: Option<PathBuf>,
    pub character_summary: CharacterSummary,
}

#[derive(Clone)]
pub struct CharacterSummary {
    pub sprite_num: usize,
}

impl CharacterVO {
    pub fn from_character(
        model: Character,
        project_path: &PathBuf,
        summary: CharacterSummary,
    ) -> Self {
        Self {
            id: model.id,
            character_name: model.name,
            character_code: model.code,
            description: model.description,
            character_avatar: model.avatar_path.map(|path| project_path.join(path)),
            character_summary: summary,
        }
    }
}
