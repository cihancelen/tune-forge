use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use common::{rfc3339, ApiResponse, AppError, RenderJobId, RenderStatus, UserId};
use domain::entities::RenderJob;
use serde::Serialize;
use utoipa::ToSchema;

use super::parse_id;
use super::projects::load_visible_project;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;

#[derive(Debug, Serialize, ToSchema)]
pub struct RenderJobResponse {
    pub id: String,
    pub project_id: String,
    /// One of: Pending, Processing, Completed, Failed
    pub status: String,
    /// Path of the rendered WAV, set once the job is completed
    pub asset_url: Option<String>,
    pub error_message: Option<String>,
    pub created_at: String,
    pub completed_at: Option<String>,
}

impl From<RenderJob> for RenderJobResponse {
    fn from(job: RenderJob) -> Self {
        Self {
            id: job.id.to_string(),
            project_id: job.project_id.to_string(),
            status: job.status.as_str().to_string(),
            asset_url: job.asset_url,
            error_message: job.error_message,
            created_at: rfc3339(job.created_at),
            completed_at: job.completed_at.map(rfc3339),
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
    security(("bearer_auth" = [])),
    tag = "render"
)]
pub async fn start_render(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Extension(user_id): Extension<UserId>,
) -> Result<(StatusCode, Json<ApiResponse<RenderJobResponse>>), ApiError> {
    let project = load_visible_project(&state, &project_id, Some(user_id)).await?;

    let job = state.render_service.start_render(project.id).await?;

    Ok((StatusCode::ACCEPTED, Json(ApiResponse::new(job.into()))))
}

async fn load_job(state: &AppState, raw_id: &str) -> Result<RenderJob, ApiError> {
    let job_id = RenderJobId(parse_id(raw_id, "render job")?);
    let job = state
        .render_service
        .get_job(job_id)
        .await?
        .ok_or_else(|| AppError::not_found("Render job"))?;
    Ok(job)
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
) -> ApiResult<RenderJobResponse> {
    let job = load_job(&state, &job_id).await?;
    Ok(Json(ApiResponse::new(job.into())))
}

#[utoipa::path(
    get,
    path = "/render-jobs/{job_id}/audio",
    params(
        ("job_id" = String, Path, description = "Render job ID")
    ),
    responses(
        (status = 200, description = "Rendered audio", content_type = "audio/wav", body = Vec<u8>),
        (status = 404, description = "Render job not found or not completed yet"),
    ),
    tag = "render"
)]
pub async fn get_render_audio(
    State(state): State<AppState>,
    Path(job_id): Path<String>,
) -> Result<Response, ApiError> {
    let job = load_job(&state, &job_id).await?;
    if job.status != RenderStatus::Completed {
        return Err(AppError::not_found("Rendered audio").into());
    }

    let wav = state.render_service.get_audio(job.id).await?;

    Ok((
        [
            (header::CONTENT_TYPE, "audio/wav".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("inline; filename=\"{}.wav\"", job.id),
            ),
        ],
        wav,
    )
        .into_response())
}
