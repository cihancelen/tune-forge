use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_expiry_hours: u64,
    pub minio_endpoint: String,
    pub minio_access_key: String,
    pub minio_secret_key: String,
    pub minio_bucket: String,
    pub stripe_secret_key: String,
    pub stripe_webhook_secret: String,
    pub stripe_api_base: String,
    pub stripe_currency: String,
    pub server_host: String,
    pub server_port: u16,
    pub cors_origins: Vec<String>,
}

fn var_or(name: &str, default: &str) -> String {
    env::var(name).unwrap_or_else(|_| default.to_string())
}

impl AppConfig {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        Self {
            database_url: var_or(
                "DATABASE_URL",
                "postgres://postgres:password@localhost:5432/soundbuilder",
            ),
            jwt_secret: var_or("JWT_SECRET", "your-secret-key"),
            jwt_expiry_hours: var_or("JWT_EXPIRY_HOURS", "24").parse().unwrap_or(24),
            minio_endpoint: var_or("MINIO_ENDPOINT", "http://localhost:9000"),
            minio_access_key: var_or("MINIO_ACCESS_KEY", "minioadmin"),
            minio_secret_key: var_or("MINIO_SECRET_KEY", "minioadmin"),
            minio_bucket: var_or("MINIO_BUCKET", "soundbuilder"),
            stripe_secret_key: var_or("STRIPE_SECRET_KEY", ""),
            stripe_webhook_secret: var_or("STRIPE_WEBHOOK_SECRET", ""),
            stripe_api_base: var_or("STRIPE_API_BASE", "https://api.stripe.com"),
            stripe_currency: var_or("STRIPE_CURRENCY", "usd"),
            server_host: var_or("SERVER_HOST", "0.0.0.0"),
            server_port: var_or("SERVER_PORT", "3000").parse().unwrap_or(3000),
            cors_origins: var_or("CORS_ORIGINS", "http://localhost:3000,http://localhost:3001")
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
        }
    }
}
