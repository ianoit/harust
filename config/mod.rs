use serde::Deserialize;
use std::env;
pub struct AppConfig {
    pub app_name: String,
    pub app_env: String,
    pub app_key: String,
    pub app_debug: bool,
    pub app_url: String,
}

impl AppConfig {
    pub fn new() -> Self {
        Self {
            app_name: env::var("APP_NAME").unwrap_or_else(|_| "Harust".into()),
            app_env: env::var("APP_ENV").unwrap_or_else(|_| "local".into()),
            app_key: env::var("APP_KEY").unwrap_or_else(|_| "".into()),
            app_debug: env::var("APP_DEBUG").unwrap_or_else(|_| "true".into()) == "true",
            app_url: env::var("APP_URL").unwrap_or_else(|_| "http://localhost:8000".into()),
        }
    }
}
