use axum::{
    extract::{Request, State},
    http::{header::AUTHORIZATION, StatusCode},
    middleware::Next,
    response::Response,
};
use common::{AppError, Result, UserId};
use crate::state::AppState;

pub async fn auth_middleware(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let auth_header = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|header| header.to_str().ok());
    
    let token = match auth_header {
        Some(header) if header.starts_with("Bearer ") => {
            &header[7..] // Remove "Bearer " prefix
        }
        _ => {
            return Err(StatusCode::UNAUTHORIZED);
        }
    };
    
    let user_id = state.auth_service
        .extract_user_id_from_token(token)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    
    // Add user_id to request extensions
    request.extensions_mut().insert(user_id);
    
    Ok(next.run(request).await)
}

pub fn extract_user_id(request: &Request) -> Option<UserId> {
    request.extensions().get::<UserId>().cloned()
}
