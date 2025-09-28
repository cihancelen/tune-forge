use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use tower::ServiceBuilder;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod routes;
mod middleware;
mod state;
mod handlers;

use state::AppState;
use routes::create_router;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::auth::signup,
        handlers::auth::login,
        handlers::auth::me,
        handlers::projects::create_project,
        handlers::projects::get_project,
        handlers::projects::get_feed,
        handlers::render::start_render,
        handlers::render::get_render_job,
        handlers::presets::get_presets,
        handlers::presets::create_preset,
        handlers::payment::create_checkout,
    ),
    components(
        schemas(
            common::ApiResponse<()>,
            common::PaginatedResponse<()>,
            common::Claims,
            domain::entities::User,
            domain::entities::Project,
            domain::entities::Track,
            domain::entities::Clip,
            domain::entities::Preset,
            render::job::RenderJob,
        )
    ),
    tags(
        (name = "auth", description = "Authentication endpoints"),
        (name = "projects", description = "Project management endpoints"),
        (name = "render", description = "Audio rendering endpoints"),
        (name = "presets", description = "Preset marketplace endpoints"),
        (name = "payment", description = "Payment processing endpoints"),
    ),
)]
struct ApiDoc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "api=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = common::AppConfig::from_env()?;
    
    // Initialize services
    let app_state = AppState::new(config).await?;
    
    // Create router
    let app = create_router(app_state)
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(
                    CorsLayer::new()
                        .allow_origin(Any)
                        .allow_methods(Any)
                        .allow_headers(Any),
                ),
        );

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    tracing::info!("Server starting...");
    tracing::info!("Server running on http://0.0.0.0:3000");
    tracing::info!("API documentation available at http://0.0.0.0:3000/docs");
    
    axum::serve(listener, app).await?;
    
    Ok(())
}
