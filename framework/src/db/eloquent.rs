use sea_orm::{
    ActiveModelTrait, DatabaseConnection, EntityTrait, IntoActiveModel, PrimaryKeyTrait, ModelTrait,
};
use crate::exceptions::AppError;
use async_trait::async_trait;

#[async_trait]
pub trait Eloquent<M, A>
where
    Self: EntityTrait<Model = M>,
    M: ModelTrait + IntoActiveModel<A> + Send + Sync + sea_orm::FromQueryResult + serde::de::DeserializeOwned,
    A: ActiveModelTrait<Entity = Self> + Send + Sync + sea_orm::ActiveModelBehavior,
{
    async fn all(db: &DatabaseConnection) -> Result<Vec<M>, AppError> {
        <Self as EntityTrait>::find().all(db).await.map_err(AppError::Database)
    }

    async fn find_or_fail(id: <<Self as EntityTrait>::PrimaryKey as PrimaryKeyTrait>::ValueType, db: &DatabaseConnection) -> Result<M, AppError> {
        <Self as EntityTrait>::find_by_id(id).one(db).await.map_err(AppError::Database)?
            .ok_or_else(|| AppError::NotFound("Record not found".to_string()))
    }

    /// Membuat record baru dari tipe data apapun yang bisa di-serialize ke JSON (seperti $request->all() di Laravel)
    async fn create<V: serde::Serialize + Send>(data: V, db: &DatabaseConnection) -> Result<M, AppError> {
        let json_value = serde_json::to_value(data)
            .map_err(|e| AppError::InternalError(format!("Serialization error: {}", e)))?;
        
        let active_model = A::from_json(json_value)
            .map_err(|e| AppError::InternalError(format!("JSON parsing error: {}", e)))?;
            
        let inserted = active_model.insert(db).await.map_err(AppError::Database)?;
        Ok(inserted)
    }

    // Add basic wrappers for insert / delete as needed
}
