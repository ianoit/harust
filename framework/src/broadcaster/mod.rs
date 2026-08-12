use std::collections::HashMap;
use tokio::sync::{broadcast, RwLock};

/// BroadcastManager menyimpan daftar channel aktif.
/// Menggunakan RwLock agar bisa ditambahkan channel baru secara dinamis (Thread-Safe).
pub struct BroadcastManager {
    channels: RwLock<HashMap<String, broadcast::Sender<String>>>,
}

impl BroadcastManager {
    pub fn new() -> Self {
        Self {
            channels: RwLock::new(HashMap::new()),
        }
    }

    /// Mendapatkan channel berdasarkan nama. Jika belum ada, otomatis membuat channel baru.
    /// Kapasitas default adalah 1024 pesan.
    pub async fn get_channel(&self, name: &str) -> broadcast::Sender<String> {
        let mut channels = self.channels.write().await;
        
        if let Some(tx) = channels.get(name) {
            return tx.clone();
        }
        
        let (tx, _rx) = broadcast::channel(1024);
        channels.insert(name.to_string(), tx.clone());
        tx
    }

    /// Mendaftarkan listener baru (Subscriber) ke sebuah channel
    pub async fn subscribe(&self, channel_name: &str) -> broadcast::Receiver<String> {
        let tx = self.get_channel(channel_name).await;
        tx.subscribe()
    }

    /// Menyiarkan (Broadcast) pesan ke seluruh client yang terhubung ke sebuah channel
    pub async fn broadcast(&self, channel_name: &str, message: &str) {
        let tx = self.get_channel(channel_name).await;
        // Kita abaikan Result karena mungkin saja tidak ada subscriber yang listen (yang wajar)
        let _ = tx.send(message.to_string());
    }
}
