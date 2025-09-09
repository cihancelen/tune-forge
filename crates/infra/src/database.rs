use sqlx::{PgPool, Pool, Postgres};
use common::{AppError, Result, AppConfig};

pub type DbPool = Pool<Postgres>;

pub async fn create_pool(config: &AppConfig) -> Result<DbPool> {
    let pool = PgPool::connect(&config.database_url)
        .await
        .map_err(|e| AppError::Database(e))?;
    
    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| AppError::Database(e))?;
    
    Ok(pool)
}
