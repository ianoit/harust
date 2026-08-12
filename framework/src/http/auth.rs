use axum::{
    async_trait,
    extract::{FromRef, FromRequestParts, Request},
    http::request::Parts,
};
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use sea_orm::EntityTrait;
use serde::{Deserialize, Serialize};

use crate::exceptions::AppError;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i32,     // User ID
    pub exp: usize,   // Waktu Kedaluwarsa
    pub iat: usize,   // Waktu Terbit
}

pub struct Auth;

impl Auth {
    /// Hash password menggunakan bcrypt
    pub fn hash_password(plain: &str) -> Result<String, AppError> {
        hash(plain, DEFAULT_COST).map_err(|e| AppError::InternalError(e.to_string()))
    }

    /// Verifikasi password bcrypt
    pub fn verify_password(plain: &str, hashed: &str) -> Result<bool, AppError> {
        verify(plain, hashed).map_err(|e| AppError::InternalError(e.to_string()))
    }

    /// Membuat JWT token (Sanctum/Passport equivalent)
    pub fn create_token(user_id: i32, secret: &str) -> Result<String, AppError> {
        let now = Utc::now();
        // Token valid for 24 hours
        let exp = (now + Duration::hours(24)).timestamp() as usize;
        let iat = now.timestamp() as usize;

        let claims = Claims { sub: user_id, exp, iat };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .map_err(|e| AppError::InternalError(e.to_string()))
    }

    /// Memverifikasi JWT token
    pub fn verify_token(token: &str, secret: &str) -> Result<Claims, AppError> {
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| AppError::Unauthorized("Invalid or expired token".into()))?;

        Ok(token_data.claims)
    }

    // --- WEB SESSION AUTHENTICATION ---

    pub async fn login(session: &tower_sessions::Session, user_id: i32) -> Result<(), AppError> {
        session.insert("auth_user_id", user_id).await
            .map_err(|e| AppError::InternalError(e.to_string()))
    }

    pub async fn logout(session: &tower_sessions::Session) -> Result<(), AppError> {
        session.remove_value("auth_user_id").await
            .map_err(|e| AppError::InternalError(e.to_string()))?;
        session.flush().await
            .map_err(|e| AppError::InternalError(e.to_string()))?;
        Ok(())
    }

    pub async fn id(session: &tower_sessions::Session) -> Result<Option<i32>, AppError> {
        session.get("auth_user_id").await
            .map_err(|e| AppError::InternalError(e.to_string()))
    }

    pub async fn check(session: &tower_sessions::Session) -> Result<bool, AppError> {
        Ok(Self::id(session).await?.is_some())
    }
}


