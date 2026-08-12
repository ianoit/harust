use sea_orm::{DatabaseConnection, EntityTrait, PaginatorTrait, Select};
use serde::{Deserialize, Serialize};

/// Query string untuk mengatur paginasi
#[derive(Deserialize)]
pub struct PaginationQuery {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

/// Helper untuk melalukan operasi paginasi ala Laravel
pub struct Paginator;

impl Paginator {
    /// Paginasi dengan transformer (Resource) kustom.
    pub async fn paginate<E, T, F>(
        db: &DatabaseConnection,
        select: Select<E>,
        page: u64,
        per_page: u64,
        base_url: &str,
        resource_transformer: F,
    ) -> serde_json::Value
    where
        E: EntityTrait,
        <E as EntityTrait>::Model: sea_orm::FromQueryResult + Sync + Send + 'static,
        T: Serialize,
        F: Fn(<E as EntityTrait>::Model) -> T,
    {
        // Hitung total sebelum mengambil halaman (untuk kalkulasi last_page)
        let paginator = select.paginate(db, per_page);
        let total_items = paginator.num_items().await.unwrap_or(0);
        let total_pages = paginator.num_pages().await.unwrap_or(1);
        
        // Ambil data halaman (sea_orm menggunakan index 0-based)
        let page_index = if page > 0 { page - 1 } else { 0 };
        let items = paginator.fetch_page(page_index).await.unwrap_or_default();
        
        // Transformasikan setiap item
        let transformed_items: Vec<T> = items.into_iter().map(resource_transformer).collect();

        // Hitung tautan next dan prev
        let next_page_url = if page < total_pages {
            Some(format!("{}?page={}", base_url, page + 1))
        } else {
            None
        };

        let prev_page_url = if page > 1 {
            Some(format!("{}?page={}", base_url, page - 1))
        } else {
            None
        };

        // Buat format JSON:API Compliance (seperti standar Laravel)
        serde_json::json!({
            "data": transformed_items,
            "meta": {
                "current_page": page,
                "per_page": per_page,
                "total": total_items,
                "last_page": total_pages,
            },
            "links": {
                "next": next_page_url,
                "prev": prev_page_url,
                "first": format!("{}?page=1", base_url),
                "last": format!("{}?page={}", base_url, total_pages),
            }
        })
    }
}
