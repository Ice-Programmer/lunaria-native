use std::path::PathBuf;

pub struct Modal {
    pub id: i64,
    pub sprite_set_id: i64,
    pub name: String,
    pub code: String,
    pub image_path: Option<PathBuf>,
    pub is_default: bool,
}
