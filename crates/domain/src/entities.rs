use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use common::{
    AssetId, ClipId, CommentId, PresetId, ProjectId, PurchaseId, RenderJobId, RenderStatus,
    TrackId, UserId,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: UserId,
    pub handle: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub pw_hash: Option<String>,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub owner_id: UserId,
    pub title: String,
    pub bpm: u32,
    pub key: String,
    pub time_signature: String,
    pub is_public: bool,
    pub parent_project_id: Option<ProjectId>,
    pub like_count: i64,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: TrackId,
    pub project_id: ProjectId,
    pub track_type: TrackType,
    pub volume: f32,
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
    pub order_index: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TrackType {
    Drums,
    Bass,
    Chords,
    Lead,
}

impl TrackType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Drums => "Drums",
            Self::Bass => "Bass",
            Self::Chords => "Chords",
            Self::Lead => "Lead",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Drums" => Some(Self::Drums),
            "Bass" => Some(Self::Bass),
            "Chords" => Some(Self::Chords),
            "Lead" => Some(Self::Lead),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Clip {
    pub id: ClipId,
    pub track_id: TrackId,
    pub start_bar: i32,
    pub length_bars: i32,
    pub pattern_json: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub id: PresetId,
    pub owner_id: UserId,
    pub name: String,
    pub category: String,
    pub data_json: serde_json::Value,
    pub price_cents: u32,
    pub is_listed: bool,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    pub id: CommentId,
    pub project_id: ProjectId,
    pub user_id: UserId,
    pub body: String,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    pub id: AssetId,
    pub project_id: ProjectId,
    pub kind: String,
    pub url: String,
    pub duration_sec: Option<i32>,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Purchase {
    pub id: PurchaseId,
    pub buyer_id: UserId,
    pub preset_id: PresetId,
    pub amount_cents: u32,
    pub stripe_payment_intent: String,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Like {
    pub user_id: UserId,
    pub project_id: ProjectId,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Follow {
    pub follower_id: UserId,
    pub followee_id: UserId,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderJob {
    pub id: RenderJobId,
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
            id: RenderJobId::new(),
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
