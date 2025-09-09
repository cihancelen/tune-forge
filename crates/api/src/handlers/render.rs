use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde::Serialize;
use utoipa::ToSchema;

use common::{ApiResponse, Result};
use render::job::RenderJob;
use crate::state::AppState;

#[derive(Debug, Serialize, ToSchema)]
pub struct RenderJobResponse {
    pub id: String,
    pub project_id: String,
    pub status: String,
    pub asset_url: Option<String>,
    pub error_message: Option<String>,
    pub created_at: String,
    pub completed_at: Option<String>,
}

impl From<RenderJob> for RenderJobResponse {
    fn from(job: RenderJob) -> Self {
        Self {
            id: job.id,
            project_id: job.project_id.0.to_string(),
            status: format!("{:?}", job.status),
            asset_url: job.asset_url,
            error_message: job.error_message,
            created_at: job.created_at.to_string(),
            completed_at: job.completed_at.map(|dt| dt.to_string()),
        }
    }
}

#[utoipa::path(
    post,
    path = "/projects/{id}/render",
    params(
        ("id" = String, Path, description = "Project ID")
    ),
    responses(
        (status = 202, description = "Render job started", body = RenderJobResponse),
        (status = 404, description = "Project not found"),
    ),
    tag = "render"
)]
pub async fn start_render(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
) -> Result<Json<ApiResponse<RenderJobResponse>>, StatusCode> {
    let project_id = uuid::Uuid::parse_str(&project_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let project_id = common::ProjectId(project_id);
    
    // Verify project exists
    state.project_repo.find_by_id(project_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    
    // Start render job
    let job_id = state.render_service.start_render(project_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    // Get the job details
    let job = state.render_service.get_job(&job_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    
    let response = RenderJobResponse::from(job);
    Ok(Json(ApiResponse::new(response)))
}

#[utoipa::path(
    get,
    path = "/render-jobs/{job_id}",
    params(
        ("job_id" = String, Path, description = "Render job ID")
    ),
    responses(
        (status = 200, description = "Render job status", body = RenderJobResponse),
        (status = 404, description = "Render job not found"),
    ),
    tag = "render"
)]
pub async fn get_render_job(
    State(state): State<AppState>,
    Path(job_id): Path<String>,
) -> Result<Json<ApiResponse<RenderJobResponse>>, StatusCode> {
    let job = state.render_service.get_job(&job_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    
    let response = RenderJobResponse::from(job);
    Ok(Json(ApiResponse::new(response)))
}
