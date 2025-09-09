use axum::{
    middleware,
    routing::{get, post},
    Router,
};
use crate::{
    handlers,
    middleware::auth_middleware,
    state::AppState,
};

pub fn create_router(state: AppState) -> Router {
    Router::new()
        // Auth routes (no auth required)
        .route("/auth/signup", post(handlers::auth::signup))
        .route("/auth/login", post(handlers::auth::login))
        
        // Public routes
        .route("/feed", get(handlers::projects::get_feed))
        .route("/presets", get(handlers::presets::get_presets))
        .route("/projects/:id", get(handlers::projects::get_project))
        .route("/render-jobs/:job_id", get(handlers::render::get_render_job))
        
        // Protected routes
        .route("/me", get(handlers::auth::me))
        .route("/projects", post(handlers::projects::create_project))
        .route("/projects/:id/tracks", post(handlers::projects::create_track))
        .route("/tracks/:id/clips", post(handlers::projects::create_clip))
        .route("/projects/:id/render", post(handlers::render::start_render))
        .route("/projects/:id/like", post(handlers::projects::like_project))
        .route("/projects/:id/comments", post(handlers::projects::create_comment))
        .route("/presets", post(handlers::presets::create_preset))
        .route("/checkout/preset/:id", post(handlers::payment::create_checkout))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .with_state(state)
}
