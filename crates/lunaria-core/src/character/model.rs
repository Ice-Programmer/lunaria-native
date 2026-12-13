use std::path::PathBuf;

pub struct Character {
    pub id: i64,
    pub name: String,
    pub code: String,
    pub description: String,
    pub avatar_path: Option<PathBuf>,
}

pub struct CharacterSpriteVariant {
    pub name: String,
    pub code: String,
    pub image_path: PathBuf,
    pub is_default: bool,
}
