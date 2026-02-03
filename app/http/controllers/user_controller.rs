use axum::{
    extract::{Path, State},
    Json,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set, ActiveValue::NotSet, 
    ModelTrait, QueryOrder
};
use serde_json::{json, Value};
use crate::app::Models::{user, post};
use crate::app::Providers::AppState;
use crate::app::Exceptions::AppError;
use validator::Validate;

// GET /users
pub async fn index(
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    // Access default connection
    let db = &state.db.default;
    
    // Example: Access secondary connection explicitly if needed
    // let mysql_db = state.db.connection(Some("mysql"));

    let users = user::Entity::find()
        .order_by_desc(user::Column::Id)
        .all(db)
        .await?;

    Ok(Json(json!(users)))
}

// POST /users
pub async fn store(
    State(state): State<AppState>,
    Json(payload): Json<user::Model>,
) -> Result<Json<Value>, AppError> {
    let db = &state.db.default;

    payload.validate().map_err(AppError::Validation)?;

    let new_user = user::ActiveModel {
        id: NotSet,
        name: Set(payload.name),
        email: Set(payload.email),
        password: Set(payload.password),
        created_at: Set(chrono::Utc::now().naive_utc()),
        updated_at: Set(chrono::Utc::now().naive_utc()),
    };

    let user_inserted = new_user.insert(db).await?;

    Ok(Json(json!({
        "message": "User created successfully",
        "data": user_inserted
    })))
}

// GET /users/{id} with Posts
pub async fn show(
    Path(id): Path<i32>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let db = &state.db.default;

    let user = user::Entity::find_by_id(id)
        .one(db)
        .await?
        .ok_or(AppError::NotFound)?;

    let posts = user.find_related(post::Entity)
        .all(db)
        .await?;

    Ok(Json(json!({
        "user": user,
        "posts": posts
    })))
}
