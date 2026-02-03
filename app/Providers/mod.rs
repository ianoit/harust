use crate::database::DatabaseManager;

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseManager,
}
