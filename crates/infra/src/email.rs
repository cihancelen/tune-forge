use common::Result;

/// Email delivery is not wired to a provider yet: messages are only logged.
#[derive(Default)]
pub struct EmailService;

impl EmailService {
    pub fn new() -> Self {
        Self
    }

    pub async fn send_welcome_email(&self, handle: &str, display_name: &str) -> Result<()> {
        tracing::info!("Mock: Sending welcome email to {} ({})", handle, display_name);
        Ok(())
    }

    pub async fn send_purchase_confirmation(
        &self,
        handle: &str,
        preset_name: &str,
        amount_cents: u32,
    ) -> Result<()> {
        tracing::info!(
            "Mock: Sending purchase confirmation to {} for {} ({} cents)",
            handle,
            preset_name,
            amount_cents
        );
        Ok(())
    }
}
