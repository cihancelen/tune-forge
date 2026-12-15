use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

use crate::handlers;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::health,
        handlers::auth::signup,
        handlers::auth::login,
        handlers::auth::me,
        handlers::projects::create_project,
        handlers::projects::get_project,
        handlers::projects::get_feed,
        handlers::projects::create_track,
        handlers::projects::create_clip,
        handlers::projects::fork_project,
        handlers::projects::like_project,
        handlers::projects::unlike_project,
        handlers::projects::create_comment,
        handlers::projects::get_comments,
        handlers::render::start_render,
        handlers::render::get_render_job,
        handlers::render::get_render_audio,
        handlers::presets::get_presets,
        handlers::presets::get_preset,
        handlers::presets::create_preset,
        handlers::payment::create_checkout,
        handlers::payment::stripe_webhook,
    ),
    components(schemas(
        handlers::HealthResponse,
        handlers::auth::SignupRequest,
        handlers::auth::LoginRequest,
        handlers::auth::AuthResponse,
        handlers::auth::UserResponse,
        handlers::projects::CreateProjectRequest,
        handlers::projects::CreateTrackRequest,
        handlers::projects::CreateClipRequest,
        handlers::projects::CreateCommentRequest,
        handlers::projects::ProjectResponse,
        handlers::projects::ProjectDetailResponse,
        handlers::projects::TrackResponse,
        handlers::projects::ClipResponse,
        handlers::projects::CommentResponse,
        handlers::projects::LikeResponse,
        handlers::render::RenderJobResponse,
        handlers::presets::CreatePresetRequest,
        handlers::presets::PresetResponse,
        handlers::payment::CheckoutResponse,
        handlers::payment::WebhookResponse,
    )),
    modifiers(&BearerAuth),
    tags(
        (name = "health", description = "Service health"),
        (name = "auth", description = "Authentication endpoints"),
        (name = "projects", description = "Project management endpoints"),
        (name = "render", description = "Audio rendering endpoints"),
        (name = "presets", description = "Preset marketplace endpoints"),
        (name = "payment", description = "Payment processing endpoints"),
    ),
    info(
        title = "SoundBuilder API",
        description = "Responses are wrapped as `{ \"data\": ..., \"message\": null }`; the schemas below describe `data`. Paginated endpoints put `{ data, page, per_page, total, total_pages }` inside it. Errors are `{ \"error\": \"...\" }`."
    )
)]
pub struct ApiDoc;

struct BearerAuth;

impl Modify for BearerAuth {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer_auth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        );
    }
}
