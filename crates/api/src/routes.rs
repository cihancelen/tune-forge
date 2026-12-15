use axum::routing::{get, post};
use axum::{middleware, Router};

use crate::handlers;
use crate::middleware::auth_middleware;
use crate::state::AppState;

pub fn create_router(state: AppState) -> Router {
    // Routes that work without a token.
    let public = Router::new()
        .route("/health", get(handlers::health))
        .route("/auth/signup", post(handlers::auth::signup))
        .route("/auth/login", post(handlers::auth::login))
        .route("/feed", get(handlers::projects::get_feed))
        .route("/presets", get(handlers::presets::get_presets))
        .route("/presets/:id", get(handlers::presets::get_preset))
        .route("/projects/:id", get(handlers::projects::get_project))
        .route("/projects/:id/comments", get(handlers::projects::get_comments))
        .route("/render-jobs/:job_id", get(handlers::render::get_render_job))
        .route("/render-jobs/:job_id/audio", get(handlers::render::get_render_audio))
        .route("/webhooks/stripe", post(handlers::payment::stripe_webhook));

    // Routes that require a bearer token. The auth layer is applied to this
    // router only, so it does not leak onto the public routes above.
    let protected = Router::new()
        .route("/me", get(handlers::auth::me))
        .route("/projects", post(handlers::projects::create_project))
        .route("/projects/:id/tracks", post(handlers::projects::create_track))
        .route("/tracks/:id/clips", post(handlers::projects::create_clip))
        .route("/projects/:id/fork", post(handlers::projects::fork_project))
        .route("/projects/:id/render", post(handlers::render::start_render))
        .route(
            "/projects/:id/like",
            post(handlers::projects::like_project).delete(handlers::projects::unlike_project),
        )
        .route("/projects/:id/comments", post(handlers::projects::create_comment))
        .route("/presets", post(handlers::presets::create_preset))
        .route("/checkout/preset/:id", post(handlers::payment::create_checkout))
        .route_layer(middleware::from_fn_with_state(state.clone(), auth_middleware));

    public.merge(protected).with_state(state)
}
