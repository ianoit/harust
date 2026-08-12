use async_trait::async_trait;
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::state::AppState;
use crate::exceptions::AppError;

#[async_trait]
pub trait Listener: Send + Sync + 'static {
    async fn handle(&self, event: &(dyn Any + Send + Sync), state: Arc<AppState>) -> Result<(), AppError>;
}

pub struct EventManager {
    listeners: RwLock<HashMap<TypeId, Vec<Box<dyn Listener>>>>,
}

impl EventManager {
    pub fn new() -> Self {
        Self {
            listeners: RwLock::new(HashMap::new()),
        }
    }

    /// Mendaftarkan Listener ke sebuah Event (tipe E)
    pub async fn listen<E: 'static + Send + Sync, L: Listener>(&self, listener: L) {
        let mut map = self.listeners.write().await;
        map.entry(TypeId::of::<E>())
            .or_default()
            .push(Box::new(listener));
    }

    /// Menembakkan Event ke semua Listener yang terdaftar
    pub async fn dispatch<E: 'static + Send + Sync>(&self, event: E, state: Arc<AppState>) -> Result<(), AppError> {
        let map = self.listeners.read().await;
        
        if let Some(listeners) = map.get(&TypeId::of::<E>()) {
            let any_event = &event as &(dyn Any + Send + Sync);
            for listener in listeners {
                listener.handle(any_event, state.clone()).await?;
            }
        }
        
        Ok(())
    }
}
