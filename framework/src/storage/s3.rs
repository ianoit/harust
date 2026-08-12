use super::StorageDriver;
use async_trait::async_trait;
use crate::exceptions::AppError;
use object_store::aws::AmazonS3Builder;
use object_store::ObjectStore;
use object_store::path::Path as ObjectPath;
use bytes::Bytes;
use std::sync::Arc;

pub struct S3Driver {
    store: Arc<dyn ObjectStore>,
}

impl S3Driver {
    pub fn new(bucket: &str, region: &str, access_key: &str, secret_key: &str) -> Self {
        let s3 = AmazonS3Builder::new()
            .with_bucket_name(bucket)
            .with_region(region)
            .with_access_key_id(access_key)
            .with_secret_access_key(secret_key)
            .build()
            .unwrap_or_else(|e| {
                tracing::error!("Failed to build S3 driver: {}", e);
                std::process::exit(1);
            });
            
        Self {
            store: Arc::new(s3),
        }
    }
}

#[async_trait]
impl StorageDriver for S3Driver {
    async fn put(&self, path: &str, contents: &[u8]) -> Result<(), AppError> {
        let object_path = ObjectPath::from(path);
        let data = Bytes::copy_from_slice(contents);
        self.store.put(&object_path, data.into()).await.map_err(|e| {
            AppError::InternalError(format!("S3 put error: {}", e))
        })?;
        Ok(())
    }

    async fn get(&self, path: &str) -> Result<Vec<u8>, AppError> {
        let object_path = ObjectPath::from(path);
        let result = self.store.get(&object_path).await.map_err(|e| {
            AppError::NotFound(format!("S3 get error: {}", e))
        })?;
        let bytes = result.bytes().await.map_err(|e| {
            AppError::InternalError(format!("S3 read bytes error: {}", e))
        })?;
        Ok(bytes.to_vec())
    }

    async fn delete(&self, path: &str) -> Result<(), AppError> {
        let object_path = ObjectPath::from(path);
        self.store.delete(&object_path).await.map_err(|e| {
            AppError::InternalError(format!("S3 delete error: {}", e))
        })?;
        Ok(())
    }

    async fn exists(&self, path: &str) -> Result<bool, AppError> {
        let object_path = ObjectPath::from(path);
        match self.store.head(&object_path).await {
            Ok(_) => Ok(true),
            Err(object_store::Error::NotFound { .. }) => Ok(false),
            Err(e) => Err(AppError::InternalError(format!("S3 exists error: {}", e))),
        }
    }
}
