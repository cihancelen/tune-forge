use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::{Extension, Json};
use common::{rfc3339, ApiResponse, AppError, PaginatedResponse, PresetId, UserId};
use domain::builders::PresetBuilder;
use domain::entities::Preset;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{parse_id, PageParams};
use crate::error::{ApiError, ApiResult};
use crate::middleware::user_from_headers;
use crate::state::AppState;

fn default_listed() -> bool {
    true
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreatePresetRequest {
    pub name: String,
    pub category: String,
    pub data_json: serde_json::Value,
    pub price_cents: u32,
    /// Whether the preset appears in the marketplace (default: true)
    #[serde(default = "default_listed")]
    pub is_listed: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PresetResponse {
    pub id: String,
    pub owner_id: String,
    pub name: String,
    pub category: String,
    /// The preset contents. Omitted for paid presets the caller has not bought.
    pub data_json: Option<serde_json::Value>,
    pub price_cents: u32,
    pub is_listed: bool,
    pub created_at: String,
}

impl PresetResponse {
    fn new(preset: Preset, include_data: bool) -> Self {
        Self {
            id: preset.id.to_string(),
            owner_id: preset.owner_id.to_string(),
            name: preset.name,
            category: preset.category,
            data_json: include_data.then_some(preset.data_json),
            price_cents: preset.price_cents,
            is_listed: preset.is_listed,
            created_at: rfc3339(preset.created_at),
        }
    }
}

#[utoipa::path(
    get,
    path = "/presets",
    params(PageParams),
    responses(
        (status = 200, description = "Paginated marketplace listing, newest first", body = [PresetResponse]),
    ),
    tag = "presets"
)]
pub async fn get_presets(
    State(state): State<AppState>,
    Query(page): Query<PageParams>,
) -> ApiResult<PaginatedResponse<PresetResponse>> {
    let presets = state.preset_repo.find_listed(page.limit(), page.offset()).await?;
    let total = state.preset_repo.count_listed().await?;

    // The listing only reveals the contents of free presets.
    let data = presets
        .into_iter()
        .map(|preset| {
            let free = preset.price_cents == 0;
            PresetResponse::new(preset, free)
        })
        .collect();

    Ok(Json(ApiResponse::new(PaginatedResponse::new(
        data,
        page.page(),
        page.per_page(),
        total,
    ))))
}

#[utoipa::path(
    get,
    path = "/presets/{id}",
    params(
        ("id" = String, Path, description = "Preset ID")
    ),
    responses(
        (status = 200, description = "Preset details; includes data_json when the preset is free, owned or purchased by the caller", body = PresetResponse),
        (status = 404, description = "Preset not found"),
    ),
    tag = "presets"
)]
pub async fn get_preset(
    State(state): State<AppState>,
    Path(preset_id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<PresetResponse> {
    let preset_id = PresetId(parse_id(&preset_id, "preset")?);
    let viewer = user_from_headers(&state, &headers);

    let preset = state
        .preset_repo
        .find_by_id(preset_id)
        .await?
        .filter(|preset| preset.is_listed || Some(preset.owner_id) == viewer)
        .ok_or_else(|| AppError::not_found("Preset"))?;

    let has_access = preset.price_cents == 0
        || Some(preset.owner_id) == viewer
        || match viewer {
            Some(user_id) => state.purchase_repo.exists(user_id, preset.id).await?,
            None => false,
        };

    Ok(Json(ApiResponse::new(PresetResponse::new(preset, has_access))))
}

#[utoipa::path(
    post,
    path = "/presets",
    request_body = CreatePresetRequest,
    responses(
        (status = 201, description = "Preset created successfully", body = PresetResponse),
        (status = 400, description = "Validation error"),
    ),
    security(("bearer_auth" = [])),
    tag = "presets"
)]
pub async fn create_preset(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Json(payload): Json<CreatePresetRequest>,
) -> Result<(StatusCode, Json<ApiResponse<PresetResponse>>), ApiError> {
    domain::validators::validate_preset_name(&payload.name)?;
    domain::validators::validate_preset_category(&payload.category)?;
    if payload.price_cents > i32::MAX as u32 {
        return Err(AppError::validation("Price is too large").into());
    }

    let mut preset = PresetBuilder::new(payload.name, payload.category)
        .data_json(payload.data_json)
        .price_cents(payload.price_cents)
        .is_listed(payload.is_listed)
        .build()?;
    preset.owner_id = user_id;

    state.preset_repo.create(&preset).await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiResponse::new(PresetResponse::new(preset, true))),
    ))
}
