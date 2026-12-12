use sea_orm::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "character_sprite_varaint")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = true)]
    pub id: i64,

    #[sea_orm(unique_key = "character_sprite_varaint_code")]
    pub sprite_set_id: i64,

    pub name: String,

    #[sea_orm(unique_key = "character_sprite_varaint_code")]
    pub code: String,

    pub image_path: String,

    #[sea_orm(default_value = false)]
    pub is_default: bool,
}

#[derive(Copy, Clone, Debug, EnumIter)]
pub enum Relation {
    SpriteSet,
}

impl RelationTrait for Relation {
    fn def(&self) -> RelationDef {
        match self {
            Self::SpriteSet => Entity::belongs_to(crate::character_sprite_set::model::Entity)
                .from(Column::SpriteSetId)
                .to(crate::character_sprite_set::model::Column::Id)
                .on_delete(ForeignKeyAction::Cascade)
                .into(),
        }
    }
}

impl ActiveModelBehavior for ActiveModel {}
