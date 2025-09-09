use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use time::OffsetDateTime;
use utoipa::ToSchema;

use common::{ApiResponse, Result, UserId};
use domain::entities::User;
use crate::{
    middleware::extract_user_id,
    state::AppState,
};

#[derive(Debug, Deserialize, ToSchema)]
pub struct SignupRequest {
    pub handle: String,
    pub display_name: String,
    pub password: String,
    pub bio: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub handle: String,
    pub password: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserResponse {
    pub id: String,
    pub handle: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub created_at: String,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id.0.to_string(),
            handle: user.handle,
            display_name: user.display_name,
            avatar_url: user.avatar_url,
            bio: user.bio,
            created_at: user.created_at.to_string(),
        }
    }
}

#[utoipa::path(
    post,
    path = "/auth/signup",
    request_body = SignupRequest,
    responses(
        (status = 201, description = "User created successfully", body = AuthResponse),
        (status = 400, description = "Validation error"),
        (status = 409, description = "Handle already exists"),
    ),
    tag = "auth"
)]
pub async fn signup(
    State(state): State<AppState>,
    Json(payload): Json<SignupRequest>,
) -> Result<Json<ApiResponse<AuthResponse>>, StatusCode> {
    // Validate input
    domain::validators::validate_handle(&payload.handle)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    domain::validators::validate_display_name(&payload.display_name)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    if let Some(ref bio) = payload.bio {
        domain::validators::validate_bio(bio)
            .map_err(|_| StatusCode::BAD_REQUEST)?;
    }
    
    // Check if handle already exists
    if state.user_repo.find_by_handle(&payload.handle).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .is_some() {
        return Err(StatusCode::CONFLICT);
    }
    
    // Hash password
    let pw_hash = state.auth_service
        .hash_password(&payload.password)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    // Create user
    let user = User {
        id: UserId(Uuid::new_v4()),
        handle: payload.handle,
        display_name: payload.display_name,
        avatar_url: None,
        bio: payload.bio,
        pw_hash: Some(pw_hash),
        created_at: OffsetDateTime::now_utc(),
    };
    
    // Save to database
    state.user_repo.create(&user).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    // Generate token
    let token = state.auth_service
        .generate_token(user.id, state.config.jwt_expiry_hours)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    // Send welcome email
    let _ = state.email_service
        .send_welcome_email(&user.handle, &user.display_name)
        .await;
    
    let response = AuthResponse { token, user };
    Ok(Json(ApiResponse::new(response)))
}

#[utoipa::path(
    post,
    path = "/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = AuthResponse),
        (status = 401, description = "Invalid credentials"),
    ),
    tag = "auth"
)]
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<ApiResponse<AuthResponse>>, StatusCode> {
    // Find user by handle
    let user = state.user_repo.find_by_handle(&payload.handle).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;
    
    // Verify password
    let pw_hash = user.pw_hash.as_ref()
        .ok_or(StatusCode::UNAUTHORIZED)?;
    
    let is_valid = state.auth_service
        .verify_password(&payload.password, pw_hash)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    if !is_valid {
        return Err(StatusCode::UNAUTHORIZED);
    }
    
    // Generate token
    let token = state.auth_service
        .generate_token(user.id, state.config.jwt_expiry_hours)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let response = AuthResponse { token, user };
    Ok(Json(ApiResponse::new(response)))
}

#[utoipa::path(
    get,
    path = "/me",
    responses(
        (status = 200, description = "Current user info", body = UserResponse),
        (status = 401, description = "Unauthorized"),
    ),
    tag = "auth"
)]
pub async fn me(
    State(state): State<AppState>,
    request: axum::extract::Request,
) -> Result<Json<ApiResponse<UserResponse>>, StatusCode> {
    let user_id = extract_user_id(&request)
        .ok_or(StatusCode::UNAUTHORIZED)?;
    
    let user = state.user_repo.find_by_id(user_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    
    let response = UserResponse::from(user);
    Ok(Json(ApiResponse::new(response)))
}
