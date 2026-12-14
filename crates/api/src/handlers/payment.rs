use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::{Extension, Json};
use common::{ApiResponse, AppError, PresetId, UserId};
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::parse_id;
use crate::error::ApiResult;
use crate::state::AppState;

#[derive(Debug, Serialize, ToSchema)]
pub struct CheckoutResponse {
    pub payment_intent_id: String,
    /// Pass this to Stripe.js to confirm the payment on the client
    pub client_secret: String,
    pub amount_cents: u32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WebhookResponse {
    pub received: bool,
}

#[utoipa::path(
    post,
    path = "/checkout/preset/{id}",
    params(
        ("id" = String, Path, description = "Preset ID")
    ),
    responses(
        (status = 200, description = "Payment intent created", body = CheckoutResponse),
        (status = 400, description = "Preset is free or owned by the caller"),
        (status = 404, description = "Preset not found"),
        (status = 409, description = "Preset already purchased"),
        (status = 502, description = "Stripe rejected the request or is unreachable"),
    ),
    security(("bearer_auth" = [])),
    tag = "payment"
)]
pub async fn create_checkout(
    State(state): State<AppState>,
    Path(preset_id): Path<String>,
    Extension(user_id): Extension<UserId>,
) -> ApiResult<CheckoutResponse> {
    let preset_id = PresetId(parse_id(&preset_id, "preset")?);

    let preset = state
        .preset_repo
        .find_by_id(preset_id)
        .await?
        .filter(|preset| preset.is_listed)
        .ok_or_else(|| AppError::not_found("Preset"))?;

    if preset.owner_id == user_id {
        return Err(AppError::validation("You cannot buy your own preset").into());
    }
    if preset.price_cents == 0 {
        return Err(AppError::validation("This preset is free and needs no checkout").into());
    }
    if state.purchase_repo.exists(user_id, preset.id).await? {
        return Err(AppError::conflict("Preset already purchased").into());
    }

    // The price always comes from the database, never from the client.
    let intent = state
        .payment_service
        .create_payment_intent(user_id, preset.id, preset.price_cents)
        .await?;

    Ok(Json(ApiResponse::new(CheckoutResponse {
        payment_intent_id: intent.id,
        client_secret: intent.client_secret,
        amount_cents: preset.price_cents,
    })))
}

/// Receives Stripe events. A purchase is only recorded here, after Stripe
/// confirms the payment succeeded, never on the client's word.
#[utoipa::path(
    post,
    path = "/webhooks/stripe",
    request_body(content = String, description = "Raw Stripe event payload", content_type = "application/json"),
    responses(
        (status = 200, description = "Event accepted", body = WebhookResponse),
        (status = 400, description = "Malformed event"),
        (status = 401, description = "Missing or invalid Stripe-Signature header"),
    ),
    tag = "payment"
)]
pub async fn stripe_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> ApiResult<WebhookResponse> {
    let secret = &state.config.stripe_webhook_secret;
    if secret.is_empty() {
        return Err(AppError::internal("STRIPE_WEBHOOK_SECRET is not configured").into());
    }

    let signature = headers
        .get("stripe-signature")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| AppError::authentication("Missing Stripe-Signature header"))?;

    infra::verify_webhook_signature(
        &body,
        signature,
        secret,
        OffsetDateTime::now_utc().unix_timestamp(),
    )?;

    let event: serde_json::Value = serde_json::from_slice(&body)
        .map_err(|_| AppError::validation("Webhook body is not valid JSON"))?;

    if event["type"] == "payment_intent.succeeded" {
        let intent = &event["data"]["object"];
        let parse_uuid = |value: &serde_json::Value| value.as_str().and_then(|s| Uuid::parse_str(s).ok());

        let intent_id = intent["id"].as_str();
        let buyer_id = parse_uuid(&intent["metadata"]["buyer_id"]);
        let preset_id = parse_uuid(&intent["metadata"]["preset_id"]);
        let amount = intent["amount_received"]
            .as_u64()
            .or_else(|| intent["amount"].as_u64())
            .filter(|amount| *amount > 0 && *amount <= i32::MAX as u64);

        match (intent_id, buyer_id, preset_id, amount) {
            (Some(intent_id), Some(buyer_id), Some(preset_id), Some(amount)) => {
                let buyer_id = UserId(buyer_id);
                let preset_id = PresetId(preset_id);

                // Buyer or preset may have been deleted since checkout; there is
                // nothing to record then, and retrying would not help.
                let buyer = state.user_repo.find_by_id(buyer_id).await?;
                let preset = state.preset_repo.find_by_id(preset_id).await?;
                match (buyer, preset) {
                    (Some(buyer), Some(preset)) => {
                        let recorded = state
                            .purchase_repo
                            .record(buyer_id, preset_id, amount as u32, intent_id)
                            .await?;
                        if recorded {
                            let _ = state
                                .email_service
                                .send_purchase_confirmation(&buyer.handle, &preset.name, amount as u32)
                                .await;
                        }
                    }
                    _ => tracing::warn!(
                        "Payment intent {intent_id} refers to a missing buyer or preset; ignoring"
                    ),
                }
            }
            // Payment intents created outside this app carry no preset metadata.
            _ => tracing::warn!("Ignoring payment_intent.succeeded without preset metadata"),
        }
    }

    Ok(Json(ApiResponse::new(WebhookResponse { received: true })))
}
