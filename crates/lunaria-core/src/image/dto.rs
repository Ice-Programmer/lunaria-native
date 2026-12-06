use std::path::{Path, PathBuf};

pub enum ImageDTO {
    CharacterAvatar { character_code: String },
}

impl ImageDTO {
    pub fn relative_path(&self) -> PathBuf {
        match self {
            ImageDTO::CharacterAvatar { character_code } => Path::new("asset/character")
                .join(character_code)
                .join("avatar.png"),
        }
    }
}
