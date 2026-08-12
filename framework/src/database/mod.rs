use sea_orm::{Database, DatabaseConnection, DbErr};
use std::env;
use std::collections::HashMap;

pub mod pagination;

// We can define a struct to hold multiple connections
#[derive(Debug)]
pub struct DatabaseManager {
    // Default connection
    pub default: DatabaseConnection,
    
    // Named connections (e.g., "mysql_read", "analytics_pg")
    pub connections: HashMap<String, DatabaseConnection>,
}

impl DatabaseManager {
    // Helper to get a specific connection or fallback to default
    pub fn connection(&self, name: Option<&str>) -> &DatabaseConnection {
        match name {
            Some(n) => self.connections.get(n).unwrap_or(&self.default),
            None => &self.default,
        }
    }
}

pub async fn connect() -> Result<DatabaseManager, DbErr> {
    // 1. Connect Default DB (Usually Postgres)
    let default_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let default_conn = Database::connect(&default_url).await?;

    let mut connections = HashMap::new();

    // 2. Optional: Connect Secondary DB (e.g. MySQL)
    if let Ok(mysql_url) = env::var("DB_MYSQL_URL") {
        let mysql_conn = Database::connect(&mysql_url).await?;
        connections.insert("mysql".to_string(), mysql_conn);
        println!("Connected to secondary DB: mysql");
    }

    // 3. Optional: Connect SQLite or others
    if let Ok(sqlite_url) = env::var("DB_SQLITE_URL") {
        let sqlite_conn = Database::connect(&sqlite_url).await?;
        connections.insert("sqlite".to_string(), sqlite_conn);
        println!("Connected to secondary DB: sqlite");
    }

    // MongoDB would need strict separation since SeaORM is SQL-only.
    // If you need Mongo, we'd add `mongodb::Client` here too, 
    // but typically frameworks separate SQL vs NoSQL abstractons.
    
    println!("Default Database connected: {}", default_url);
    
    Ok(DatabaseManager {
        default: default_conn,
        connections,
    })
}
