use stripe::{Client as StripeClient, CreatePaymentIntent, CreatePaymentIntentRequest, Currency};
use common::{AppError, Result, AppConfig, UserId, PresetId};

pub struct PaymentService {
    client: StripeClient,
    currency: Currency,
}

impl PaymentService {
    pub fn new(config: &AppConfig) -> Self {
        let client = StripeClient::new(&config.stripe_secret_key);
        let currency = Currency::from_str(&config.stripe_currency)
            .unwrap_or(Currency::Usd);
        
        Self { client, currency }
    }
    
    pub async fn create_payment_intent(
        &self,
        buyer_id: UserId,
        preset_id: PresetId,
        amount_cents: u32,
    ) -> Result<String> {
        let request = CreatePaymentIntentRequest {
            amount: Some(amount_cents as i64),
            currency: Some(self.currency),
            metadata: Some({
                let mut metadata = std::collections::HashMap::new();
                metadata.insert("buyer_id".to_string(), buyer_id.0.to_string());
                metadata.insert("preset_id".to_string(), preset_id.0.to_string());
                metadata
            }),
            ..Default::default()
        };
        
        let payment_intent = self.client
            .payment_intents()
            .create(CreatePaymentIntent::from(request))
            .await
            .map_err(|e| AppError::Stripe(e))?;
        
        Ok(payment_intent.id)
    }
    
    pub async fn get_payment_intent(&self, payment_intent_id: &str) -> Result<stripe::PaymentIntent> {
        self.client
            .payment_intents()
            .retrieve(payment_intent_id, &[])
            .await
            .map_err(|e| AppError::Stripe(e))
    }
}

impl Currency {
    fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "usd" => Some(Currency::Usd),
            "eur" => Some(Currency::Eur),
            "gbp" => Some(Currency::Gbp),
            _ => None,
        }
    }
}
