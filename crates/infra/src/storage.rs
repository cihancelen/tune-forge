use std::collections::HashMap;
use std::sync::Mutex;

use aws_sdk_s3::config::{BehaviorVersion, Credentials, Region};
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::Client as S3Client;
use common::{AppConfig, AppError, Result};

enum Backend {
    S3 { client: S3Client, bucket: String },
    Memory(Mutex<HashMap<String, Vec<u8>>>),
}

/// Object storage for rendered audio. Backed by S3/MinIO in production and by
/// an in-memory map in tests.
pub struct StorageService {
    backend: Backend,
}

impl StorageService {
    pub async fn new(config: &AppConfig) -> Result<Self> {
        let credentials = Credentials::new(
            &config.minio_access_key,
            &config.minio_secret_key,
            None,
            None,
            "minio",
        );

        let s3_config = aws_sdk_s3::Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new("us-east-1"))
            .credentials_provider(credentials)
            .endpoint_url(&config.minio_endpoint)
            .force_path_style(true)
            .build();

        let client = S3Client::from_conf(s3_config);

        // Create the bucket; an "already exists" answer is the normal case.
        if let Err(e) = client.create_bucket().bucket(&config.minio_bucket).send().await {
            let service_error = e.into_service_error();
            if !service_error.is_bucket_already_owned_by_you()
                && !service_error.is_bucket_already_exists()
            {
                tracing::warn!(
                    "Could not create bucket '{}': {}. Uploads will fail until storage is reachable.",
                    config.minio_bucket,
                    service_error
                );
            }
        }

        Ok(Self {
            backend: Backend::S3 { client, bucket: config.minio_bucket.clone() },
        })
    }

    pub fn in_memory() -> Self {
        Self { backend: Backend::Memory(Mutex::new(HashMap::new())) }
    }

    pub async fn upload_file(&self, key: &str, data: Vec<u8>, content_type: &str) -> Result<()> {
        match &self.backend {
            Backend::S3 { client, bucket } => {
                client
                    .put_object()
                    .bucket(bucket)
                    .key(key)
                    .content_type(content_type)
                    .body(ByteStream::from(data))
                    .send()
                    .await
                    .map_err(|e| AppError::Storage(e.into_service_error().to_string()))?;
            }
            Backend::Memory(files) => {
                files.lock().unwrap().insert(key.to_string(), data);
            }
        }
        Ok(())
    }

    pub async fn download_file(&self, key: &str) -> Result<Vec<u8>> {
        match &self.backend {
            Backend::S3 { client, bucket } => {
                let output = client
                    .get_object()
                    .bucket(bucket)
                    .key(key)
                    .send()
                    .await
                    .map_err(|e| {
                        let service_error = e.into_service_error();
                        if service_error.is_no_such_key() {
                            AppError::not_found(format!("file {key}"))
                        } else {
                            AppError::Storage(service_error.to_string())
                        }
                    })?;
                let bytes = output
                    .body
                    .collect()
                    .await
                    .map_err(|e| AppError::Storage(e.to_string()))?;
                Ok(bytes.into_bytes().to_vec())
            }
            Backend::Memory(files) => files
                .lock()
                .unwrap()
                .get(key)
                .cloned()
                .ok_or_else(|| AppError::not_found(format!("file {key}"))),
        }
    }

    pub async fn delete_file(&self, key: &str) -> Result<()> {
        match &self.backend {
            Backend::S3 { client, bucket } => {
                client
                    .delete_object()
                    .bucket(bucket)
                    .key(key)
                    .send()
                    .await
                    .map_err(|e| AppError::Storage(e.into_service_error().to_string()))?;
            }
            Backend::Memory(files) => {
                files.lock().unwrap().remove(key);
            }
        }
        Ok(())
    }
}
