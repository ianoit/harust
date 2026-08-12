use serde::Deserialize;
use std::env;
#[derive(Clone, Debug)]
pub struct AppConfig {
    pub app_name: String,
    pub app_env: String,
    pub app_key: String,
    pub app_debug: bool,
    pub app_url: String,
    
    // --- Security & Protection ---
    pub jwt_secret: String,
    pub cors_origins: String, // Contoh: "http://localhost:3000,https://myweb.com"
    pub db_pool_min: u32,
    pub db_pool_max: u32,
    pub mail_host: String,
    pub mail_port: u16,
    pub mail_username: Option<String>,
    pub mail_password: Option<String>,
    pub mail_from_address: String,
    pub throttle_limit: u64, // Request per menit
}

impl AppConfig {
    pub fn new() -> Self {
        Self {
            app_name: env::var("APP_NAME").unwrap_or_else(|_| "Harust".into()),
            app_env: env::var("APP_ENV").unwrap_or_else(|_| "local".into()),
            app_key: env::var("APP_KEY").unwrap_or_else(|_| "".into()),
            app_debug: env::var("APP_DEBUG").unwrap_or_else(|_| "true".into()) == "true",
            app_url: env::var("APP_URL").unwrap_or_else(|_| "http://localhost:8000".into()),
            
            jwt_secret: env::var("JWT_SECRET").unwrap_or_else(|_| "super-secret-key-for-harust-framework".into()),
            cors_origins: env::var("CORS_ALLOWED_ORIGINS").unwrap_or_else(|_| "*".into()),
            db_pool_min: env::var("DB_POOL_MIN").unwrap_or_else(|_| "1".into()).parse().unwrap_or(1),
            db_pool_max: env::var("DB_POOL_MAX").unwrap_or_else(|_| "10".into()).parse().unwrap_or(10),
            mail_host: env::var("MAIL_HOST").unwrap_or_else(|_| "smtp.mailtrap.io".into()),
            mail_port: env::var("MAIL_PORT").unwrap_or_else(|_| "2525".into()).parse().unwrap_or(2525),
            mail_username: env::var("MAIL_USERNAME").ok(),
            mail_password: env::var("MAIL_PASSWORD").ok(),
            mail_from_address: env::var("MAIL_FROM_ADDRESS").unwrap_or_else(|_| "hello@example.com".into()),
            throttle_limit: env::var("THROTTLE_LIMIT_PER_MIN")
                .unwrap_or_else(|_| "60".into())
                .parse()
                .unwrap_or(60),
        }
    }
}
