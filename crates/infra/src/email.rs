use common::{AppError, Result};

pub struct EmailService;

impl EmailService {
    pub fn new() -> Self {
        Self
    }
    
    pub async fn send_welcome_email(&self, email: &str, display_name: &str) -> Result<()> {
        // Mock email sending - in a real implementation, this would use an email service
        tracing::info!("Mock: Sending welcome email to {} ({})", email, display_name);
        Ok(())
    }
    
    pub async fn send_purchase_confirmation(&self, email: &str, preset_name: &str, amount_cents: u32) -> Result<()> {
        // Mock email sending
        tracing::info!("Mock: Sending purchase confirmation to {} for {} ({} cents)", email, preset_name, amount_cents);
        Ok(())
    }
    
    pub async fn send_render_complete_notification(&self, email: &str, project_title: &str, download_url: &str) -> Result<()> {
        // Mock email sending
        tracing::info!("Mock: Sending render complete notification to {} for {} at {}", email, project_title, download_url);
        Ok(())
    }
}
