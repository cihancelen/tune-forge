use std::sync::Arc;

use common::{AppConfig, Result};
use infra::{
    AssetRepository, AuthService, ClipRepository, CommentRepository, DbPool, EmailService,
    LikeRepository, PaymentService, PresetRepository, ProjectRepository, PurchaseRepository,
    RenderJobRepository, StorageService, TrackRepository, UserRepository,
};
use render::RenderService;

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
    pub like_repo: Arc<LikeRepository>,
    pub comment_repo: Arc<CommentRepository>,
    pub purchase_repo: Arc<PurchaseRepository>,
}

impl AppState {
    /// Connects to the database (running migrations) and to object storage.
    pub async fn new(config: AppConfig) -> Result<Self> {
        let db_pool = infra::create_pool(&config).await?;
        let storage = StorageService::new(&config).await?;
        let state = Self::from_parts(config, db_pool, storage);
        state.render_service.recover_interrupted_jobs().await?;
        Ok(state)
    }

    /// Builds the state from an existing pool and storage backend.
    pub fn from_parts(config: AppConfig, db_pool: DbPool, storage: StorageService) -> Self {
        let auth_service = Arc::new(AuthService::new(&config.jwt_secret));
        let storage_service = Arc::new(storage);
        let payment_service = Arc::new(PaymentService::new(&config));
        let email_service = Arc::new(EmailService::new());

        let user_repo = Arc::new(UserRepository::new(db_pool.clone()));
        let project_repo = Arc::new(ProjectRepository::new(db_pool.clone()));
        let track_repo = Arc::new(TrackRepository::new(db_pool.clone()));
        let clip_repo = Arc::new(ClipRepository::new(db_pool.clone()));
        let preset_repo = Arc::new(PresetRepository::new(db_pool.clone()));
        let like_repo = Arc::new(LikeRepository::new(db_pool.clone()));
        let comment_repo = Arc::new(CommentRepository::new(db_pool.clone()));
        let purchase_repo = Arc::new(PurchaseRepository::new(db_pool.clone()));

        let render_service = Arc::new(RenderService::new(
            Arc::new(RenderJobRepository::new(db_pool.clone())),
            project_repo.clone(),
            track_repo.clone(),
            clip_repo.clone(),
            Arc::new(AssetRepository::new(db_pool.clone())),
            storage_service.clone(),
        ));

        Self {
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
            like_repo,
            comment_repo,
            purchase_repo,
        }
    }
}
