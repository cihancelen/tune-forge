use axum::extract::State;
use axum::Json;
use common::{AppError, ApiResponse};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::error::{ApiError, ApiResult};
use crate::state::AppState;

pub mod auth;
pub mod payment;
pub mod presets;
pub mod projects;
pub mod render;

const DEFAULT_PER_PAGE: u32 = 20;
const MAX_PER_PAGE: u32 = 100;

#[derive(Debug, Default, Deserialize, IntoParams)]
pub struct PageParams {
    /// Page number, starting at 1
    pub page: Option<u32>,
    /// Items per page (1-100, default 20)
    pub per_page: Option<u32>,
}

impl PageParams {
    pub fn page(&self) -> u32 {
        self.page.unwrap_or(1).max(1)
    }

    pub fn per_page(&self) -> u32 {
        self.per_page.unwrap_or(DEFAULT_PER_PAGE).clamp(1, MAX_PER_PAGE)
    }

    pub fn limit(&self) -> i64 {
        self.per_page() as i64
    }

    pub fn offset(&self) -> i64 {
        (self.page() as i64 - 1) * self.per_page() as i64
    }
}

/// Parses a path segment as a UUID, answering 400 instead of axum's default rejection.
pub fn parse_id(raw: &str, what: &str) -> Result<Uuid, ApiError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation(format!("Invalid {what} ID")).into())
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
}

#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "Service and database are reachable", body = HealthResponse),
    ),
    tag = "health"
)]
pub async fn health(State(state): State<AppState>) -> ApiResult<HealthResponse> {
    sqlx_ping(&state).await?;
    Ok(Json(ApiResponse::new(HealthResponse { status: "ok".to_string() })))
}

async fn sqlx_ping(state: &AppState) -> Result<(), ApiError> {
    state
        .db_pool
        .acquire()
        .await
        .map(|_| ())
        .map_err(|e| AppError::Database(e.to_string()).into())
}
