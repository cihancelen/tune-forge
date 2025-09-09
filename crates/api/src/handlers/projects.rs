use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use utoipa::ToSchema;

use common::{ApiResponse, PaginatedResponse, Result, ProjectId, UserId};
use domain::entities::*;
use domain::builders::*;
use crate::{
    middleware::extract_user_id,
    state::AppState,
};

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateProjectRequest {
    pub title: String,
    pub bpm: u32,
    pub key: String,
    pub time_signature: String,
    pub is_public: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTrackRequest {
    pub track_type: String,
    pub volume: f32,
    pub pan: f32,
    pub order_index: i32,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateClipRequest {
    pub start_bar: i32,
    pub length_bars: i32,
    pub pattern_json: serde_json::Value,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateCommentRequest {
    pub body: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProjectResponse {
    pub id: String,
    pub owner_id: String,
    pub title: String,
    pub bpm: u32,
    pub key: String,
    pub time_signature: String,
    pub is_public: bool,
    pub parent_project_id: Option<String>,
    pub created_at: String,
}

impl From<Project> for ProjectResponse {
    fn from(project: Project) -> Self {
        Self {
            id: project.id.0.to_string(),
            owner_id: project.owner_id.0.to_string(),
            title: project.title,
            bpm: project.bpm,
            key: project.key,
            time_signature: project.time_signature,
            is_public: project.is_public,
            parent_project_id: project.parent_project_id.map(|id| id.0.to_string()),
            created_at: project.created_at.to_string(),
        }
    }
}

#[utoipa::path(
    post,
    path = "/projects",
    request_body = CreateProjectRequest,
    responses(
        (status = 201, description = "Project created successfully", body = ProjectResponse),
        (status = 400, description = "Validation error"),
    ),
    tag = "projects"
)]
pub async fn create_project(
    State(state): State<AppState>,
    request: axum::extract::Request,
    Json(payload): Json<CreateProjectRequest>,
) -> Result<Json<ApiResponse<ProjectResponse>>, StatusCode> {
    let user_id = extract_user_id(&request)
        .ok_or(StatusCode::UNAUTHORIZED)?;
    
    // Validate input
    domain::validators::validate_project_title(&payload.title)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    domain::validators::validate_bpm(payload.bpm)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    domain::validators::validate_key(&payload.key)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    domain::validators::validate_time_signature(&payload.time_signature)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    // Create project using builder
    let mut project = SoundProjectBuilder::new(payload.title)
        .bpm(payload.bpm)
        .key(payload.key)
        .time_signature(payload.time_signature)
        .is_public(payload.is_public)
        .build()
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    // Set owner
    project.owner_id = user_id;
    
    // Save to database
    state.project_repo.create(&project).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let response = ProjectResponse::from(project);
    Ok(Json(ApiResponse::new(response)))
}

#[utoipa::path(
    get,
    path = "/projects/{id}",
    params(
        ("id" = String, Path, description = "Project ID")
    ),
    responses(
        (status = 200, description = "Project details", body = ProjectResponse),
        (status = 404, description = "Project not found"),
    ),
    tag = "projects"
)]
pub async fn get_project(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
) -> Result<Json<ApiResponse<ProjectResponse>>, StatusCode> {
    let project_id = Uuid::parse_str(&project_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let project_id = ProjectId(project_id);
    
    let project = state.project_repo.find_by_id(project_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    
    let response = ProjectResponse::from(project);
    Ok(Json(ApiResponse::new(response)))
}

#[utoipa::path(
    get,
    path = "/feed",
    responses(
        (status = 200, description = "Public projects feed", body = PaginatedResponse<ProjectResponse>),
    ),
    tag = "projects"
)]
pub async fn get_feed(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<PaginatedResponse<ProjectResponse>>>, StatusCode> {
    let projects = state.project_repo.find_public_projects(20, 0).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let project_responses: Vec<ProjectResponse> = projects
        .into_iter()
        .map(ProjectResponse::from)
        .collect();
    
    let response = PaginatedResponse {
        data: project_responses,
        page: 1,
        per_page: 20,
        total: 0, // Would need a count query in real implementation
        total_pages: 1,
    };
    
    Ok(Json(ApiResponse::new(response)))
}

#[utoipa::path(
    post,
    path = "/projects/{id}/tracks",
    params(
        ("id" = String, Path, description = "Project ID")
    ),
    request_body = CreateTrackRequest,
    responses(
        (status = 201, description = "Track created successfully"),
        (status = 400, description = "Validation error"),
        (status = 404, description = "Project not found"),
    ),
    tag = "projects"
)]
pub async fn create_track(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(payload): Json<CreateTrackRequest>,
) -> Result<Json<ApiResponse<()>>, StatusCode> {
    let project_id = Uuid::parse_str(&project_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let project_id = ProjectId(project_id);
    
    // Verify project exists
    state.project_repo.find_by_id(project_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    
    // Parse track type
    let track_type = match payload.track_type.as_str() {
        "Drums" => TrackType::Drums,
        "Bass" => TrackType::Bass,
        "Chords" => TrackType::Chords,
        "Lead" => TrackType::Lead,
        _ => return Err(StatusCode::BAD_REQUEST),
    };
    
    // Create track using builder
    let mut track = TrackBuilder::new(track_type)
        .volume(payload.volume)
        .pan(payload.pan)
        .order_index(payload.order_index)
        .build()
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    // Set project ID
    track.project_id = project_id;
    
    // Save to database
    state.track_repo.create(&track).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(ApiResponse::new(())))
}

#[utoipa::path(
    post,
    path = "/tracks/{id}/clips",
    params(
        ("id" = String, Path, description = "Track ID")
    ),
    request_body = CreateClipRequest,
    responses(
        (status = 201, description = "Clip created successfully"),
        (status = 400, description = "Validation error"),
        (status = 404, description = "Track not found"),
    ),
    tag = "projects"
)]
pub async fn create_clip(
    State(state): State<AppState>,
    Path(track_id): Path<String>,
    Json(payload): Json<CreateClipRequest>,
) -> Result<Json<ApiResponse<()>>, StatusCode> {
    let track_id = Uuid::parse_str(&track_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let track_id = TrackId(track_id);
    
    // Create clip using builder
    let mut clip = ClipBuilder::new()
        .start_bar(payload.start_bar)
        .length_bars(payload.length_bars)
        .pattern_json(payload.pattern_json)
        .build()
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    // Set track ID
    clip.track_id = track_id;
    
    // Save to database
    state.clip_repo.create(&clip).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(ApiResponse::new(())))
}

#[utoipa::path(
    post,
    path = "/projects/{id}/like",
    params(
        ("id" = String, Path, description = "Project ID")
    ),
    responses(
        (status = 200, description = "Project liked successfully"),
        (status = 404, description = "Project not found"),
    ),
    tag = "projects"
)]
pub async fn like_project(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    request: axum::extract::Request,
) -> Result<Json<ApiResponse<()>>, StatusCode> {
    let user_id = extract_user_id(&request)
        .ok_or(StatusCode::UNAUTHORIZED)?;
    
    let project_id = Uuid::parse_str(&project_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let project_id = ProjectId(project_id);
    
    // Verify project exists
    state.project_repo.find_by_id(project_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    
    // TODO: Implement like functionality in repository
    // For now, just return success
    
    Ok(Json(ApiResponse::new(())))
}

#[utoipa::path(
    post,
    path = "/projects/{id}/comments",
    params(
        ("id" = String, Path, description = "Project ID")
    ),
    request_body = CreateCommentRequest,
    responses(
        (status = 201, description = "Comment created successfully"),
        (status = 400, description = "Validation error"),
        (status = 404, description = "Project not found"),
    ),
    tag = "projects"
)]
pub async fn create_comment(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    request: axum::extract::Request,
    Json(payload): Json<CreateCommentRequest>,
) -> Result<Json<ApiResponse<()>>, StatusCode> {
    let user_id = extract_user_id(&request)
        .ok_or(StatusCode::UNAUTHORIZED)?;
    
    let project_id = Uuid::parse_str(&project_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let project_id = ProjectId(project_id);
    
    // Validate comment body
    domain::validators::validate_comment_body(&payload.body)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    // Verify project exists
    state.project_repo.find_by_id(project_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    
    // TODO: Implement comment creation in repository
    // For now, just return success
    
    Ok(Json(ApiResponse::new(())))
}
