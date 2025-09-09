use serde::{Deserialize, Serialize};
use uuid::Uuid;
use time::OffsetDateTime;
use common::{ProjectId, RenderStatus};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderJob {
    pub id: String,
    pub project_id: ProjectId,
    pub status: RenderStatus,
    pub asset_url: Option<String>,
    pub error_message: Option<String>,
    pub created_at: OffsetDateTime,
    pub completed_at: Option<OffsetDateTime>,
}

impl RenderJob {
    pub fn new(project_id: ProjectId) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            project_id,
            status: RenderStatus::Pending,
            asset_url: None,
            error_message: None,
            created_at: OffsetDateTime::now_utc(),
            completed_at: None,
        }
    }
    
    pub fn mark_processing(&mut self) {
        self.status = RenderStatus::Processing;
    }
    
    pub fn mark_completed(&mut self, asset_url: String) {
        self.status = RenderStatus::Completed;
        self.asset_url = Some(asset_url);
        self.completed_at = Some(OffsetDateTime::now_utc());
    }
    
    pub fn mark_failed(&mut self, error_message: String) {
        self.status = RenderStatus::Failed;
        self.error_message = Some(error_message);
        self.completed_at = Some(OffsetDateTime::now_utc());
    }
}
