use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use common::{ApiResponse, PaginatedResponse, Result, UserId};
use domain::entities::Preset;
use domain::builders::PresetBuilder;
use crate::{
    middleware::extract_user_id,
    state::AppState,
};

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreatePresetRequest {
    pub name: String,
    pub category: String,
    pub data_json: serde_json::Value,
    pub price_cents: u32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PresetResponse {
    pub id: String,
    pub owner_id: String,
    pub name: String,
    pub category: String,
    pub data_json: serde_json::Value,
    pub price_cents: u32,
    pub is_listed: bool,
    pub created_at: String,
}

impl From<Preset> for PresetResponse {
    fn from(preset: Preset) -> Self {
        Self {
            id: preset.id.0.to_string(),
            owner_id: preset.owner_id.0.to_string(),
            name: preset.name,
            category: preset.category,
            data_json: preset.data_json,
            price_cents: preset.price_cents,
            is_listed: preset.is_listed,
            created_at: preset.created_at.to_string(),
        }
    }
}

#[utoipa::path(
    get,
    path = "/presets",
    responses(
        (status = 200, description = "Listed presets", body = PaginatedResponse<PresetResponse>),
    ),
    tag = "presets"
)]
pub async fn get_presets(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<PaginatedResponse<PresetResponse>>>, StatusCode> {
    let presets = state.preset_repo.find_listed(20, 0).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let preset_responses: Vec<PresetResponse> = presets
        .into_iter()
        .map(PresetResponse::from)
        .collect();
    
    let response = PaginatedResponse {
        data: preset_responses,
        page: 1,
        per_page: 20,
        total: 0, // Would need a count query in real implementation
        total_pages: 1,
    };
    
    Ok(Json(ApiResponse::new(response)))
}

#[utoipa::path(
    post,
    path = "/presets",
    request_body = CreatePresetRequest,
    responses(
        (status = 201, description = "Preset created successfully", body = PresetResponse),
        (status = 400, description = "Validation error"),
    ),
    tag = "presets"
)]
pub async fn create_preset(
    State(state): State<AppState>,
    request: axum::extract::Request,
    Json(payload): Json<CreatePresetRequest>,
) -> Result<Json<ApiResponse<PresetResponse>>, StatusCode> {
    let user_id = extract_user_id(&request)
        .ok_or(StatusCode::UNAUTHORIZED)?;
    
    // Validate input
    domain::validators::validate_preset_name(&payload.name)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    domain::validators::validate_preset_category(&payload.category)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    // Create preset using builder
    let mut preset = PresetBuilder::new(payload.name, payload.category)
        .data_json(payload.data_json)
        .price_cents(payload.price_cents)
        .build()
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    // Set owner
    preset.owner_id = user_id;
    
    // Save to database
    state.preset_repo.create(&preset).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let response = PresetResponse::from(preset);
    Ok(Json(ApiResponse::new(response)))
}
