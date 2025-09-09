use std::sync::Arc;
use common::{AppConfig, Result};
use infra::{
    database::DbPool,
    auth::AuthService,
    storage::StorageService,
    payment::PaymentService,
    email::EmailService,
    repositories::*,
};
use render::service::RenderService;

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub db_pool: DbPool,
    pub auth_service: Arc<AuthService>,
    pub storage_service: Arc<StorageService>,
    pub payment_service: Arc<PaymentService>,
    pub email_service: Arc<EmailService>,
    pub render_service: Arc<RenderService>,
    
    // Repositories
    pub user_repo: Arc<UserRepository>,
    pub project_repo: Arc<ProjectRepository>,
    pub track_repo: Arc<TrackRepository>,
    pub clip_repo: Arc<ClipRepository>,
    pub preset_repo: Arc<PresetRepository>,
}

impl AppState {
    pub async fn new(config: AppConfig) -> Result<Self> {
        // Initialize database pool
        let db_pool = infra::database::create_pool(&config).await?;
        
        // Initialize services
        let auth_service = Arc::new(AuthService::new(&config.jwt_secret));
        let storage_service = Arc::new(StorageService::new(&config).await?);
        let payment_service = Arc::new(PaymentService::new(&config));
        let email_service = Arc::new(EmailService::new());
        let render_service = Arc::new(RenderService::new());
        
        // Initialize repositories
        let user_repo = Arc::new(UserRepository::new(db_pool.clone()));
        let project_repo = Arc::new(ProjectRepository::new(db_pool.clone()));
        let track_repo = Arc::new(TrackRepository::new(db_pool.clone()));
        let clip_repo = Arc::new(ClipRepository::new(db_pool.clone()));
        let preset_repo = Arc::new(PresetRepository::new(db_pool.clone()));
        
        Ok(Self {
            config,
            db_pool,
            auth_service,
            storage_service,
            payment_service,
            email_service,
            render_service,
            user_repo,
            project_repo,
            track_repo,
            clip_repo,
            preset_repo,
        })
    }
}
