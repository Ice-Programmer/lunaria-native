use crate::character::dto::CreateCharacterDTO;
use crate::character::model::Character;
use crate::character::repository::CharacterRepository;
use crate::project::ProjectService;
use anyhow::Result;
use lunaria_di::service;
use std::sync::Arc;

#[derive(Clone)]
#[service]
pub struct CharacterService {
    repository: Arc<dyn CharacterRepository>,
    project_service: ProjectService,
}

impl CharacterService {
    pub async fn list(&self) -> Result<Vec<Character>> {
        self.repository.list().await
    }

    pub async fn create_character(&self, dto: CreateCharacterDTO) -> Result<()> {
        dto.validate()?;

        //
        // // 获取 project dir
        // self.project_service.list_recent()

        Ok(())
    }
}
