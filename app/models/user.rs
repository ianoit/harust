use crate::app::Models::prelude::*;

// =====================================================================
// 1. DEFINISI KOLOM (Seperti $fillable & tipe data di Laravel)
// =====================================================================
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Deserialize, Serialize, Validate)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key)]
    #[serde(skip_deserializing)]
    pub id: i32,
    
    #[validate(length(min = 3, message = "Name must be at least 3 characters"))]
    pub name: String,
    
    #[validate(email(message = "Invalid email format"))]
    #[sea_orm(unique)]
    pub email: String,
    
    #[serde(skip_serializing)]
    pub password: String,
    
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

// =====================================================================
// 2. DEFINISI RELASI (Seperti method relasi public function posts() di Laravel)
// =====================================================================
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
}

// =====================================================================
// 3. RUST BOILERPLATE (Di-generate otomatis oleh Artisan, abaikan saja)
// =====================================================================
impl ActiveModelBehavior for ActiveModel {}
impl Eloquent<Model, ActiveModel> for Entity {}
