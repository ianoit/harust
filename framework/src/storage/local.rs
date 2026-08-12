use super::StorageDriver;
use async_trait::async_trait;
use crate::exceptions::AppError;
use std::path::{Path, PathBuf};
use tokio::fs;

pub struct LocalDriver {
    root: PathBuf,
}

impl LocalDriver {
    pub fn new(root: &str) -> Self {
        Self {
            root: PathBuf::from(root),
        }
    }

    fn full_path(&self, path: &str) -> PathBuf {
        self.root.join(path)
    }
}

#[async_trait]
impl StorageDriver for LocalDriver {
    async fn put(&self, path: &str, contents: &[u8]) -> Result<(), AppError> {
        let p = self.full_path(path);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).await.map_err(|e| {
                AppError::InternalError(format!("Failed to create directories: {}", e))
            })?;
        }
        
        fs::write(&p, contents).await.map_err(|e| {
            AppError::InternalError(format!("Failed to write file {}: {}", path, e))
        })?;

        Ok(())
    }

    async fn get(&self, path: &str) -> Result<Vec<u8>, AppError> {
        let p = self.full_path(path);
        fs::read(&p).await.map_err(|e| {
            AppError::NotFound(format!("File {} not found or cannot be read: {}", path, e))
        })
    }

    async fn delete(&self, path: &str) -> Result<(), AppError> {
        let p = self.full_path(path);
        fs::remove_file(&p).await.map_err(|e| {
            AppError::InternalError(format!("Failed to delete file {}: {}", path, e))
        })?;
        Ok(())
    }

    async fn exists(&self, path: &str) -> Result<bool, AppError> {
        let p = self.full_path(path);
        Ok(Path::new(&p).exists())
    }
}
