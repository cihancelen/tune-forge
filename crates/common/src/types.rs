use serde::{Deserialize, Serialize};
use uuid::Uuid;
use time::OffsetDateTime;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserId(pub Uuid);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectId(pub Uuid);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TrackId(pub Uuid);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ClipId(pub Uuid);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PresetId(pub Uuid);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CommentId(pub Uuid);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AssetId(pub Uuid);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PurchaseId(pub Uuid);

// JWT Claims
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // user_id
    pub exp: i64,
    pub iat: i64,
}

// API Response types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub data: T,
    pub message: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn new(data: T) -> Self {
        Self {
            data,
            message: None,
        }
    }
    
    pub fn with_message(data: T, message: String) -> Self {
        Self {
            data,
            message: Some(message),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub page: u32,
    pub per_page: u32,
    pub total: u64,
    pub total_pages: u32,
}

// Render job status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RenderStatus {
    Pending,
    Processing,
    Completed,
    Failed,
}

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
