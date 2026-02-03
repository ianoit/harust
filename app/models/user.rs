use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use validator::Validate;

// --- MODEL DEFINITION (Active Record) ---
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Deserialize, Serialize, Validate)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(skip_deserializing)] // ID tidak boleh di-input user
    pub id: i32,
    
    #[validate(length(min = 3, message = "Name must be at least 3 characters"))]
    pub name: String,
    
    #[validate(email(message = "Invalid email format"))]
    #[sea_orm(unique)]
    pub email: String,
    
    #[serde(skip_serializing)] // Password jangan dikirim balik ke API
    pub password: String,
    
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

// --- RELATIONS (Eloquent: $this->hasMany) ---
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::post::Entity")]
    Post,
}

impl Related<super::post::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Post.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
