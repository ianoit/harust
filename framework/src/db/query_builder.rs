use sea_orm::{DatabaseConnection, EntityTrait, PaginatorTrait, Select};
use serde::Serialize;
use crate::exceptions::AppError;

/// Struktur kembalian untuk Pagination layaknya Laravel LengthAwarePaginator
#[derive(Serialize)]
pub struct PaginatedData<T> {
    pub data: Vec<T>,
    pub total: u64,
    pub per_page: u64,
    pub current_page: u64,
    pub last_page: u64,
}

/// Spatie-like QueryBuilder
pub struct QueryBuilder<E>
where
    E: EntityTrait,
    E::Model: sea_orm::FromQueryResult + Sync + Send,
{
    select: Select<E>,
}

impl<E> QueryBuilder<E>
where
    E: EntityTrait,
    E::Model: sea_orm::FromQueryResult + Sync + Send,
{
    /// Mirip dengan QueryBuilder::for(Contact::class)
    pub fn for_model(_entity: E) -> Self {
        Self {
            select: E::find(),
        }
    }

    /// Mensimulasikan allowedFilters(['nama', 'subjek'])
    pub fn allowed_filters(self, _filters: &[&str]) -> Self {
        // TODO: Map filter dinamis dari query string ke SeaORM Column
        self
    }

    /// Mensimulasikan orderBy('id', 'desc')
    pub fn order_by_desc(self, _column: &str) -> Self {
        // TODO: Map string nama kolom ke Enum Column SeaORM
        self
    }

    /// Menjalankan query dan mengembalikan paginator
    pub async fn paginate(self, per_page: u64, db: &DatabaseConnection) -> Result<PaginatedData<E::Model>, AppError> {
        let paginator = self.select.paginate(db, per_page);
        
        let total = paginator.num_items().await.map_err(AppError::Database)?;
        let last_page = paginator.num_pages().await.map_err(AppError::Database)?;
        
        // Dalam implementasi nyata, kita menangkap ?page=X dari Request (State/Harust).
        // Untuk simulasi DX, kita hardcode halaman 0 (SeaORM page 0 = halaman 1)
        let data = paginator.fetch_page(0).await.map_err(AppError::Database)?;

        Ok(PaginatedData {
            data,
            total,
            per_page,
            current_page: 1, 
            last_page,
        })
    }
}
