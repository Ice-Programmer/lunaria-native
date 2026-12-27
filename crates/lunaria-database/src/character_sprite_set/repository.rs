use crate::LocalRepository;
use crate::character_sprite_set::model;
use anyhow::Result;
use async_trait::async_trait;
use lunaria_core::character_sprite_set::model::CharacterSpriteSet;
use lunaria_core::character_sprite_set::repository::CharacterSpriteSetRepository;
use lunaria_di::{SourceKind, repository};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, SelectExt};

#[async_trait]
#[repository(key = SourceKind::Local)]
impl CharacterSpriteSetRepository for LocalRepository {
    async fn create(&self, character_sprite_set: CharacterSpriteSet) -> Result<()> {
        let project_db = self.project_db().await?;

        model::ActiveModel::try_from(character_sprite_set)?
            .insert(&project_db.connection)
            .await?;

        Ok(())
    }

    async fn list_by_character_id(&self, character_id: i64) -> Result<Vec<CharacterSpriteSet>> {
        let project_db = self.project_db().await?;

        let character_sprite_set_list = model::Entity::find()
            .filter(model::Column::CharacterId.eq(character_id))
            .order_by_id_asc()
            .all(&project_db.connection)
            .await?
            .into_iter()
            .map(CharacterSpriteSet::from)
            .collect::<Vec<CharacterSpriteSet>>();

        Ok(character_sprite_set_list)
    }

    async fn list(&self) -> Result<Vec<CharacterSpriteSet>> {
        let project_db = self.project_db().await?;

        let character_sprite_set_list = model::Entity::find()
            .order_by_id_asc()
            .all(&project_db.connection)
            .await?
            .into_iter()
            .map(CharacterSpriteSet::from)
            .collect::<Vec<CharacterSpriteSet>>();

        Ok(character_sprite_set_list)
    }

    async fn exists_by_code(&self, character_id: i64, code: &str) -> Result<bool> {
        let project_db = self.project_db().await?;

        let exists = model::Entity::find()
            .filter(model::Column::Code.eq(code))
            .filter(model::Column::CharacterId.eq(character_id))
            .exists(&project_db.connection)
            .await?;

        Ok(exists)
    }
}
