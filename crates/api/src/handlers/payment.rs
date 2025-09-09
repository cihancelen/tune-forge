use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use serde::Serialize;
use uuid::Uuid;
use utoipa::ToSchema;

use common::{ApiResponse, Result, UserId, PresetId};
use crate::{
    middleware::extract_user_id,
    state::AppState,
};

#[derive(Debug, Serialize, ToSchema)]
pub struct CheckoutResponse {
    pub payment_intent_id: String,
    pub client_secret: String,
}

#[utoipa::path(
    post,
    path = "/checkout/preset/{id}",
    params(
        ("id" = String, Path, description = "Preset ID")
    ),
    responses(
        (status = 200, description = "Payment intent created", body = CheckoutResponse),
        (status = 404, description = "Preset not found"),
    ),
    tag = "payment"
)]
pub async fn create_checkout(
    State(state): State<AppState>,
    Path(preset_id): Path<String>,
    request: axum::extract::Request,
) -> Result<Json<ApiResponse<CheckoutResponse>>, StatusCode> {
    let user_id = extract_user_id(&request)
        .ok_or(StatusCode::UNAUTHORIZED)?;
    
    let preset_id = Uuid::parse_str(&preset_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    let preset_id = PresetId(preset_id);
    
    // TODO: Get preset details and price from database
    // For now, use a mock price
    let amount_cents = 999; // $9.99
    
    // Create payment intent
    let payment_intent_id = state.payment_service
        .create_payment_intent(user_id, preset_id, amount_cents)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    // In a real implementation, you would get the client_secret from the payment intent
    let response = CheckoutResponse {
        payment_intent_id: payment_intent_id.clone(),
        client_secret: format!("pi_{}_secret_test", payment_intent_id),
    };
    
    Ok(Json(ApiResponse::new(response)))
}
