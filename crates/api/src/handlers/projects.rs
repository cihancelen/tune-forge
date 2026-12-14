use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::{Extension, Json};
use common::{rfc3339, ApiResponse, AppError, CommentId, PaginatedResponse, ProjectId, TrackId, UserId};
use domain::builders::*;
use domain::entities::*;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;

use super::{parse_id, PageParams};
use crate::error::{ApiError, ApiResult};
use crate::middleware::user_from_headers;
use crate::state::AppState;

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
    /// One of: Drums, Bass, Chords, Lead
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
    pub like_count: i64,
    pub created_at: String,
}

impl From<Project> for ProjectResponse {
    fn from(project: Project) -> Self {
        Self {
            id: project.id.to_string(),
            owner_id: project.owner_id.to_string(),
            title: project.title,
            bpm: project.bpm,
            key: project.key,
            time_signature: project.time_signature,
            is_public: project.is_public,
            parent_project_id: project.parent_project_id.map(|id| id.to_string()),
            like_count: project.like_count,
            created_at: rfc3339(project.created_at),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ClipResponse {
    pub id: String,
    pub track_id: String,
    pub start_bar: i32,
    pub length_bars: i32,
    pub pattern_json: serde_json::Value,
}

impl From<Clip> for ClipResponse {
    fn from(clip: Clip) -> Self {
        Self {
            id: clip.id.to_string(),
            track_id: clip.track_id.to_string(),
            start_bar: clip.start_bar,
            length_bars: clip.length_bars,
            pattern_json: clip.pattern_json,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TrackResponse {
    pub id: String,
    pub project_id: String,
    pub track_type: String,
    pub volume: f32,
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
    pub order_index: i32,
    pub clips: Vec<ClipResponse>,
}

impl TrackResponse {
    fn new(track: Track, clips: Vec<Clip>) -> Self {
        Self {
            id: track.id.to_string(),
            project_id: track.project_id.to_string(),
            track_type: track.track_type.as_str().to_string(),
            volume: track.volume,
            pan: track.pan,
            mute: track.mute,
            solo: track.solo,
            order_index: track.order_index,
            clips: clips.into_iter().map(ClipResponse::from).collect(),
        }
    }
}

/// A project together with its tracks and their clips.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProjectDetailResponse {
    #[serde(flatten)]
    pub project: ProjectResponse,
    pub tracks: Vec<TrackResponse>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CommentResponse {
    pub id: String,
    pub project_id: String,
    pub user_id: String,
    pub body: String,
    pub created_at: String,
}

impl From<Comment> for CommentResponse {
    fn from(comment: Comment) -> Self {
        Self {
            id: comment.id.to_string(),
            project_id: comment.project_id.to_string(),
            user_id: comment.user_id.to_string(),
            body: comment.body,
            created_at: rfc3339(comment.created_at),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LikeResponse {
    pub like_count: i64,
}

/// Loads a project the viewer is allowed to see. Private projects are reported
/// as missing to everyone but their owner, so their existence is not leaked.
pub(crate) async fn load_visible_project(
    state: &AppState,
    raw_id: &str,
    viewer: Option<UserId>,
) -> Result<Project, ApiError> {
    let project_id = ProjectId(parse_id(raw_id, "project")?);
    let project = state
        .project_repo
        .find_by_id(project_id)
        .await?
        .filter(|project| project.is_public || Some(project.owner_id) == viewer)
        .ok_or_else(|| AppError::not_found("Project"))?;

    Ok(project)
}

/// Loads a project that `user_id` may modify.
async fn load_owned_project(
    state: &AppState,
    raw_id: &str,
    user_id: UserId,
) -> Result<Project, ApiError> {
    let project = load_visible_project(state, raw_id, Some(user_id)).await?;
    if project.owner_id != user_id {
        return Err(AppError::authorization("Only the project owner can modify it").into());
    }
    Ok(project)
}

#[utoipa::path(
    post,
    path = "/projects",
    request_body = CreateProjectRequest,
    responses(
        (status = 201, description = "Project created successfully", body = ProjectResponse),
        (status = 400, description = "Validation error"),
    ),
    security(("bearer_auth" = [])),
    tag = "projects"
)]
pub async fn create_project(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Json(payload): Json<CreateProjectRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ProjectResponse>>), ApiError> {
    domain::validators::validate_project_title(&payload.title)?;
    domain::validators::validate_bpm(payload.bpm)?;
    domain::validators::validate_key(&payload.key)?;
    domain::validators::validate_time_signature(&payload.time_signature)?;

    let mut project = SoundProjectBuilder::new(payload.title)
        .bpm(payload.bpm)
        .key(payload.key)
        .time_signature(payload.time_signature)
        .is_public(payload.is_public)
        .build()?;
    project.owner_id = user_id;

    state.project_repo.create(&project).await?;

    Ok((StatusCode::CREATED, Json(ApiResponse::new(project.into()))))
}

#[utoipa::path(
    get,
    path = "/projects/{id}",
    params(
        ("id" = String, Path, description = "Project ID")
    ),
    responses(
        (status = 200, description = "Project details with tracks and clips", body = ProjectDetailResponse),
        (status = 404, description = "Project not found, or private and not owned by the caller"),
    ),
    tag = "projects"
)]
pub async fn get_project(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<ProjectDetailResponse> {
    let viewer = user_from_headers(&state, &headers);
    let project = load_visible_project(&state, &project_id, viewer).await?;

    let mut tracks = Vec::new();
    for track in state.track_repo.find_by_project_id(project.id).await? {
        let clips = state.clip_repo.find_by_track_id(track.id).await?;
        tracks.push(TrackResponse::new(track, clips));
    }

    Ok(Json(ApiResponse::new(ProjectDetailResponse { project: project.into(), tracks })))
}

#[utoipa::path(
    get,
    path = "/feed",
    params(PageParams),
    responses(
        (status = 200, description = "Paginated feed of public projects, newest first", body = [ProjectResponse]),
    ),
    tag = "projects"
)]
pub async fn get_feed(
    State(state): State<AppState>,
    Query(page): Query<PageParams>,
) -> ApiResult<PaginatedResponse<ProjectResponse>> {
    let projects = state
        .project_repo
        .find_public_projects(page.limit(), page.offset())
        .await?;
    let total = state.project_repo.count_public_projects().await?;

    let data = projects.into_iter().map(ProjectResponse::from).collect();
    Ok(Json(ApiResponse::new(PaginatedResponse::new(
        data,
        page.page(),
        page.per_page(),
        total,
    ))))
}

#[utoipa::path(
    post,
    path = "/projects/{id}/tracks",
    params(
        ("id" = String, Path, description = "Project ID")
    ),
    request_body = CreateTrackRequest,
    responses(
        (status = 201, description = "Track created successfully", body = TrackResponse),
        (status = 400, description = "Validation error"),
        (status = 403, description = "Caller does not own the project"),
        (status = 404, description = "Project not found"),
    ),
    security(("bearer_auth" = [])),
    tag = "projects"
)]
pub async fn create_track(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Extension(user_id): Extension<UserId>,
    Json(payload): Json<CreateTrackRequest>,
) -> Result<(StatusCode, Json<ApiResponse<TrackResponse>>), ApiError> {
    let project = load_owned_project(&state, &project_id, user_id).await?;

    let track_type = TrackType::parse(&payload.track_type).ok_or_else(|| {
        AppError::validation("Track type must be one of: Drums, Bass, Chords, Lead")
    })?;

    let mut track = TrackBuilder::new(track_type)
        .volume(payload.volume)
        .pan(payload.pan)
        .order_index(payload.order_index)
        .build()?;
    track.project_id = project.id;

    state.track_repo.create(&track).await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::new(TrackResponse::new(track, Vec::new()))),
    ))
}

#[utoipa::path(
    post,
    path = "/tracks/{id}/clips",
    params(
        ("id" = String, Path, description = "Track ID")
    ),
    request_body = CreateClipRequest,
    responses(
        (status = 201, description = "Clip created successfully", body = ClipResponse),
        (status = 400, description = "Validation error"),
        (status = 403, description = "Caller does not own the project"),
        (status = 404, description = "Track not found"),
    ),
    security(("bearer_auth" = [])),
    tag = "projects"
)]
pub async fn create_clip(
    State(state): State<AppState>,
    Path(track_id): Path<String>,
    Extension(user_id): Extension<UserId>,
    Json(payload): Json<CreateClipRequest>,
) -> Result<(StatusCode, Json<ApiResponse<ClipResponse>>), ApiError> {
    let track_id = TrackId(parse_id(&track_id, "track")?);

    // A track is only visible through a project the caller can see.
    let track = state.track_repo.find_by_id(track_id).await?;
    let project = match &track {
        Some(track) => state.project_repo.find_by_id(track.project_id).await?,
        None => None,
    }
    .filter(|project| project.is_public || project.owner_id == user_id)
    .ok_or_else(|| AppError::not_found("Track"))?;

    if project.owner_id != user_id {
        return Err(AppError::authorization("Only the project owner can modify it").into());
    }

    let mut clip = ClipBuilder::new()
        .start_bar(payload.start_bar)
        .length_bars(payload.length_bars)
        .pattern_json(payload.pattern_json)
        .build()?;
    clip.track_id = track_id;

    state.clip_repo.create(&clip).await?;

    Ok((StatusCode::CREATED, Json(ApiResponse::new(clip.into()))))
}

#[utoipa::path(
    post,
    path = "/projects/{id}/fork",
    params(
        ("id" = String, Path, description = "ID of the project to fork")
    ),
    responses(
        (status = 201, description = "Project forked; the copy includes all tracks and clips", body = ProjectResponse),
        (status = 404, description = "Project not found"),
    ),
    security(("bearer_auth" = [])),
    tag = "projects"
)]
pub async fn fork_project(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Extension(user_id): Extension<UserId>,
) -> Result<(StatusCode, Json<ApiResponse<ProjectResponse>>), ApiError> {
    let source = load_visible_project(&state, &project_id, Some(user_id)).await?;

    let fork_id = state.project_repo.fork(&source, user_id).await?;
    let fork = state
        .project_repo
        .find_by_id(fork_id)
        .await?
        .ok_or_else(|| AppError::internal("Forked project disappeared"))?;

    Ok((StatusCode::CREATED, Json(ApiResponse::new(fork.into()))))
}

#[utoipa::path(
    post,
    path = "/projects/{id}/like",
    params(
        ("id" = String, Path, description = "Project ID")
    ),
    responses(
        (status = 200, description = "Project liked (idempotent)", body = LikeResponse),
        (status = 404, description = "Project not found"),
    ),
    security(("bearer_auth" = [])),
    tag = "projects"
)]
pub async fn like_project(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Extension(user_id): Extension<UserId>,
) -> ApiResult<LikeResponse> {
    let project = load_visible_project(&state, &project_id, Some(user_id)).await?;

    state.like_repo.like(user_id, project.id).await?;
    let like_count = state.like_repo.count_for_project(project.id).await?;

    Ok(Json(ApiResponse::new(LikeResponse { like_count })))
}

#[utoipa::path(
    delete,
    path = "/projects/{id}/like",
    params(
        ("id" = String, Path, description = "Project ID")
    ),
    responses(
        (status = 200, description = "Like removed (idempotent)", body = LikeResponse),
        (status = 404, description = "Project not found"),
    ),
    security(("bearer_auth" = [])),
    tag = "projects"
)]
pub async fn unlike_project(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Extension(user_id): Extension<UserId>,
) -> ApiResult<LikeResponse> {
    let project = load_visible_project(&state, &project_id, Some(user_id)).await?;

    state.like_repo.unlike(user_id, project.id).await?;
    let like_count = state.like_repo.count_for_project(project.id).await?;

    Ok(Json(ApiResponse::new(LikeResponse { like_count })))
}

#[utoipa::path(
    post,
    path = "/projects/{id}/comments",
    params(
        ("id" = String, Path, description = "Project ID")
    ),
    request_body = CreateCommentRequest,
    responses(
        (status = 201, description = "Comment created successfully", body = CommentResponse),
        (status = 400, description = "Validation error"),
        (status = 404, description = "Project not found"),
    ),
    security(("bearer_auth" = [])),
    tag = "projects"
)]
pub async fn create_comment(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Extension(user_id): Extension<UserId>,
    Json(payload): Json<CreateCommentRequest>,
) -> Result<(StatusCode, Json<ApiResponse<CommentResponse>>), ApiError> {
    domain::validators::validate_comment_body(&payload.body)?;

    let project = load_visible_project(&state, &project_id, Some(user_id)).await?;

    let comment = Comment {
        id: CommentId::new(),
        project_id: project.id,
        user_id,
        body: payload.body,
        created_at: OffsetDateTime::now_utc(),
    };
    state.comment_repo.create(&comment).await?;

    Ok((StatusCode::CREATED, Json(ApiResponse::new(comment.into()))))
}

#[utoipa::path(
    get,
    path = "/projects/{id}/comments",
    params(
        ("id" = String, Path, description = "Project ID"),
        PageParams
    ),
    responses(
        (status = 200, description = "Paginated comments, oldest first", body = [CommentResponse]),
        (status = 404, description = "Project not found"),
    ),
    tag = "projects"
)]
pub async fn get_comments(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Query(page): Query<PageParams>,
    headers: HeaderMap,
) -> ApiResult<PaginatedResponse<CommentResponse>> {
    let viewer = user_from_headers(&state, &headers);
    let project = load_visible_project(&state, &project_id, viewer).await?;

    let comments = state
        .comment_repo
        .find_by_project_id(project.id, page.limit(), page.offset())
        .await?;
    let total = state.comment_repo.count_for_project(project.id).await?;

    let data = comments.into_iter().map(CommentResponse::from).collect();
    Ok(Json(ApiResponse::new(PaginatedResponse::new(
        data,
        page.page(),
        page.per_page(),
        total,
    ))))
}
