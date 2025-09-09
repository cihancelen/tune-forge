use aws_sdk_s3::{Client as S3Client, Config, Credentials, Region};
use aws_sdk_s3::operation::put_object::PutObjectOutput;
use aws_sdk_s3::primitives::ByteStream;
use common::{AppError, Result, AppConfig};

pub struct StorageService {
    client: S3Client,
    bucket: String,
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
        
        let s3_config = Config::builder()
            .region(Region::new("us-east-1"))
            .credentials_provider(credentials)
            .endpoint_url(&config.minio_endpoint)
            .force_path_style(true)
            .build();
        
        let client = S3Client::from_conf(s3_config);
        
        // Ensure bucket exists
        Self::ensure_bucket_exists(&client, &config.minio_bucket).await?;
        
        Ok(Self {
            client,
            bucket: config.minio_bucket.clone(),
        })
    }
    
    async fn ensure_bucket_exists(client: &S3Client, bucket: &str) -> Result<()> {
        // Try to create bucket, ignore if it already exists
        let _ = client
            .create_bucket()
            .bucket(bucket)
            .send()
            .await;
        
        Ok(())
    }
    
    pub async fn upload_file(&self, key: &str, data: Vec<u8>) -> Result<String> {
        let body = ByteStream::from(data);
        
        let _output: PutObjectOutput = self.client
            .put_object()
            .bucket(&self.bucket)
            .key(key)
            .body(body)
            .send()
            .await
            .map_err(|e| AppError::S3(e))?;
        
        // Return the URL (in a real implementation, this would be the actual URL)
        let url = format!("{}/{}", "https://example.com", key);
        Ok(url)
    }
    
    pub async fn delete_file(&self, key: &str) -> Result<()> {
        self.client
            .delete_object()
            .bucket(&self.bucket)
            .key(key)
            .send()
            .await
            .map_err(|e| AppError::S3(e))?;
        
        Ok(())
    }
    
    pub fn get_file_url(&self, key: &str) -> String {
        format!("{}/{}", "https://example.com", key)
    }
}
