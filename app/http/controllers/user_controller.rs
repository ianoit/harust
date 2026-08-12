use axum::{
    extract::{Query, State},
    response::IntoResponse,
    Json,
};
use harust_framework::state::AppState;
use harust_framework::database::pagination::{Paginator, PaginationQuery};
use crate::app::Models::user;
use sea_orm::EntityTrait;
use serde::Serialize;

#[derive(Serialize)]
pub struct UserResource {
    pub id: i32,
    pub name: String,
    pub email: String,
    // Kita SENGAJA tidak menyertakan password
}

impl From<user::Model> for UserResource {
    fn from(model: user::Model) -> Self {
        Self {
            id: model.id,
            name: model.name,
            email: model.email,
        }
    }
}

pub async fn index(
    State(state): State<AppState>,
    Query(query): Query<PaginationQuery>,
) -> impl IntoResponse {
    let page = query.page.unwrap_or(1);
    let per_page = query.per_page.unwrap_or(10);
    
    // Gunakan Paginator dengan UserResource Transformer
    let result = Paginator::paginate(
        &state.db.default,
        user::Entity::find(),
        page,
        per_page,
        "/api/users",
        |model| UserResource::from(model),
    ).await;
    
    Json(result)
}
