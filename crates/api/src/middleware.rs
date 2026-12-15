use axum::extract::{Request, State};
use axum::http::{header::AUTHORIZATION, HeaderMap};
use axum::middleware::Next;
use axum::response::Response;
use common::{AppError, UserId};

use crate::error::ApiError;
use crate::state::AppState;

/// Returns the authenticated user when the request carries a valid bearer token.
pub fn user_from_headers(state: &AppState, headers: &HeaderMap) -> Option<UserId> {
    let token = headers.get(AUTHORIZATION)?.to_str().ok()?.strip_prefix("Bearer ")?;
    state.auth_service.extract_user_id_from_token(token).ok()
}

/// Rejects requests without a valid bearer token and exposes the user id to
/// handlers through `Extension<UserId>`.
pub async fn auth_middleware(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let user_id = user_from_headers(&state, request.headers())
        .ok_or_else(|| AppError::authentication("Missing or invalid bearer token"))?;

    request.extensions_mut().insert(user_id);

    Ok(next.run(request).await)
}
