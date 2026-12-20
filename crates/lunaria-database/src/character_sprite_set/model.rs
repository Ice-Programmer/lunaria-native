use lunaria_core::character_sprite_set::model::CharacterSpriteSet;
use sea_orm::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "character_sprite_set")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,

    #[sea_orm(unique_key = "character_set_code")]
    pub character_id: i64,

    pub name: String,

    #[sea_orm(unique_key = "character_set_code")]
    pub code: String,
}

#[derive(Copy, Clone, Debug, EnumIter)]
pub enum Relation {
    Character,
}

impl RelationTrait for Relation {
    fn def(&self) -> RelationDef {
        match self {
            Self::Character => Entity::belongs_to(crate::character::model::Entity)
                .from(Column::CharacterId)
                .to(crate::character::model::Column::Id)
                .on_delete(ForeignKeyAction::Cascade)
                .into(),
        }
    }
}

impl ActiveModelBehavior for ActiveModel {}

impl From<Model> for CharacterSpriteSet {
    fn from(model: Model) -> Self {
        Self {
            character_id: model.character_id,
            name: model.name,
            code: model.code,
        }
    }
}
