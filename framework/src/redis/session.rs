use async_trait::async_trait;
use tower_sessions::{
    session::{Id, Record},
    session_store::{self, Error as SessionError},
    SessionStore,
};
use crate::redis::RedisManager;
use redis::AsyncCommands;
use std::sync::Arc;
use serde_json;

#[derive(Clone, Debug)]
pub struct RedisSessionStore {
    manager: Arc<RedisManager>,
    prefix: String,
}

impl RedisSessionStore {
    pub fn new(manager: Arc<RedisManager>, prefix: &str) -> Self {
        Self {
            manager,
            prefix: prefix.to_string(),
        }
    }

    fn key(&self, id: &Id) -> String {
        format!("{}:{}", self.prefix, id)
    }
}

#[async_trait]
impl SessionStore for RedisSessionStore {
    async fn save(&self, session: &Record) -> session_store::Result<()> {
        let mut conn = self.manager.get_connection().await
            .map_err(|e| SessionError::Backend(e.to_string()))?;
        
        let json = serde_json::to_string(session)
            .map_err(|e| SessionError::Encode(e.to_string()))?;
        
        // TTL is determined by session expiry
        let ttl = (session.expiry_date.unix_timestamp() - time::OffsetDateTime::now_utc().unix_timestamp()).max(0);

        conn.set_ex::<_, _, ()>(self.key(&session.id), json, ttl as u64).await
            .map_err(|e| SessionError::Backend(e.to_string()))?;

        Ok(())
    }

    async fn load(&self, session_id: &Id) -> session_store::Result<Option<Record>> {
        let mut conn = self.manager.get_connection().await
            .map_err(|e| SessionError::Backend(e.to_string()))?;
        
        let json: Option<String> = conn.get(self.key(session_id)).await
            .map_err(|e| SessionError::Backend(e.to_string()))?;

        if let Some(json) = json {
            let session: Record = serde_json::from_str(&json)
                .map_err(|e| SessionError::Decode(e.to_string()))?;
            Ok(Some(session))
        } else {
            Ok(None)
        }
    }

    async fn delete(&self, session_id: &Id) -> session_store::Result<()> {
        let mut conn = self.manager.get_connection().await
            .map_err(|e| SessionError::Backend(e.to_string()))?;
        
        conn.del::<_, ()>(self.key(session_id)).await
            .map_err(|e| SessionError::Backend(e.to_string()))?;
        
        Ok(())
    }
}
