use crate::LocalRepository;
use crate::character::model;
use anyhow::Result;
use async_trait::async_trait;
use lunaria_core::character::model::Character;
use lunaria_core::character::repository::CharacterRepository;
use lunaria_di::{SourceKind, repository};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, SelectExt};

#[async_trait]
#[repository(key = SourceKind::Local)]
impl CharacterRepository for LocalRepository {
    async fn create(&self, character: Character) -> Result<()> {
        let project_db = self.project_db().await?;

        model::ActiveModel::try_from(character)?
            .insert(&project_db.connection)
            .await?;

        Ok(())
    }

    async fn list(&self) -> Result<Vec<Character>> {
        let project_db = self.project_db().await?;

        let character_list = model::Entity::find()
            .order_by_id_asc()
            .all(&project_db.connection)
            .await?
            .into_iter()
            .map(Character::from)
            .collect::<Vec<Character>>();

        Ok(character_list)
    }

    async fn exists_by_code(&self, code: &str) -> Result<bool> {
        let project_db = self.project_db().await?;

        let exists = model::Entity::find()
            .filter(model::Column::Code.eq(code))
            .exists(&project_db.connection)
            .await?;

        Ok(exists)
    }

    async fn exists_by_id(&self, id: i64) -> Result<bool> {
        let project_db = self.project_db().await?;

        let exists = model::Entity::find_by_id(id)
            .exists(&project_db.connection)
            .await?;

        Ok(exists)
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<Character>> {
        let project_db = self.project_db().await?;

        let character = model::Entity::find_by_id(id)
            .one(&project_db.connection)
            .await?
            .map(Character::from);

        Ok(character)
    }
}
