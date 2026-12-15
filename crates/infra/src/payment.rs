use common::{AppConfig, AppError, PresetId, Result, UserId};
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// Maximum age of a webhook timestamp before it is rejected (replay protection).
const WEBHOOK_TOLERANCE_SECS: i64 = 300;

#[derive(Debug, Clone)]
pub struct PaymentIntent {
    pub id: String,
    pub client_secret: String,
}

/// Thin client for the Stripe REST API.
pub struct PaymentService {
    http: reqwest::Client,
    secret_key: String,
    api_base: String,
    currency: String,
}

impl PaymentService {
    pub fn new(config: &AppConfig) -> Self {
        Self {
            http: reqwest::Client::new(),
            secret_key: config.stripe_secret_key.clone(),
            api_base: config.stripe_api_base.trim_end_matches('/').to_string(),
            currency: config.stripe_currency.to_lowercase(),
        }
    }

    pub async fn create_payment_intent(
        &self,
        buyer_id: UserId,
        preset_id: PresetId,
        amount_cents: u32,
    ) -> Result<PaymentIntent> {
        if self.secret_key.is_empty() {
            return Err(AppError::Payment("STRIPE_SECRET_KEY is not configured".into()));
        }

        let params = [
            ("amount", amount_cents.to_string()),
            ("currency", self.currency.clone()),
            ("automatic_payment_methods[enabled]", "true".to_string()),
            ("metadata[buyer_id]", buyer_id.to_string()),
            ("metadata[preset_id]", preset_id.to_string()),
        ];

        let response = self
            .http
            .post(format!("{}/v1/payment_intents", self.api_base))
            .basic_auth(&self.secret_key, None::<&str>)
            .form(&params)
            .send()
            .await
            .map_err(|e| AppError::Payment(format!("Stripe request failed: {e}")))?;

        let status = response.status();
        let body: serde_json::Value = response
            .json()
            .await
            .map_err(|e| AppError::Payment(format!("Invalid Stripe response: {e}")))?;

        if !status.is_success() {
            let message = body["error"]["message"].as_str().unwrap_or("unknown error");
            return Err(AppError::Payment(format!("Stripe returned {status}: {message}")));
        }

        match (body["id"].as_str(), body["client_secret"].as_str()) {
            (Some(id), Some(client_secret)) => Ok(PaymentIntent {
                id: id.to_string(),
                client_secret: client_secret.to_string(),
            }),
            _ => Err(AppError::Payment("Stripe response is missing id or client_secret".into())),
        }
    }
}

fn webhook_mac(secret: &str, timestamp: i64, payload: &[u8]) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
        .expect("HMAC accepts keys of any length");
    mac.update(timestamp.to_string().as_bytes());
    mac.update(b".");
    mac.update(payload);
    mac
}

/// Builds a `Stripe-Signature` header value for a payload.
pub fn sign_webhook_payload(secret: &str, timestamp: i64, payload: &[u8]) -> String {
    let signature = hex::encode(webhook_mac(secret, timestamp, payload).finalize().into_bytes());
    format!("t={timestamp},v1={signature}")
}

/// Verifies a `Stripe-Signature` header (`t=<unix>,v1=<hex hmac>`) against the
/// raw request body.
pub fn verify_webhook_signature(
    payload: &[u8],
    signature_header: &str,
    secret: &str,
    now_unix: i64,
) -> Result<()> {
    let invalid = || AppError::authentication("Invalid webhook signature");

    let mut timestamp: Option<i64> = None;
    let mut signatures: Vec<Vec<u8>> = Vec::new();
    for part in signature_header.split(',') {
        match part.trim().split_once('=') {
            Some(("t", value)) => timestamp = value.parse().ok(),
            Some(("v1", value)) => {
                if let Ok(bytes) = hex::decode(value) {
                    signatures.push(bytes);
                }
            }
            _ => {}
        }
    }

    let timestamp = timestamp.ok_or_else(invalid)?;
    if (now_unix - timestamp).abs() > WEBHOOK_TOLERANCE_SECS {
        return Err(AppError::authentication("Webhook timestamp outside tolerance"));
    }

    let matches = signatures
        .iter()
        .any(|sig| webhook_mac(secret, timestamp, payload).verify_slice(sig).is_ok());

    if matches {
        Ok(())
    } else {
        Err(invalid())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_signature() {
        let header = sign_webhook_payload("whsec_test", 1_000, b"{}");
        assert!(verify_webhook_signature(b"{}", &header, "whsec_test", 1_010).is_ok());
    }

    #[test]
    fn rejects_wrong_secret_tampered_body_and_stale_timestamp() {
        let header = sign_webhook_payload("whsec_test", 1_000, b"{}");
        assert!(verify_webhook_signature(b"{}", &header, "other", 1_010).is_err());
        assert!(verify_webhook_signature(b"{ }", &header, "whsec_test", 1_010).is_err());
        assert!(verify_webhook_signature(b"{}", &header, "whsec_test", 2_000).is_err());
        assert!(verify_webhook_signature(b"{}", "garbage", "whsec_test", 1_010).is_err());
    }
}
