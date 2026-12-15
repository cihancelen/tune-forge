use axum::extract::State;
use axum::http::StatusCode;
use axum::{Extension, Json};
use common::{rfc3339, ApiResponse, AppError, UserId};
use domain::entities::User;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;

use crate::error::{ApiError, ApiResult};
use crate::state::AppState;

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
    pub user: UserResponse,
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
            id: user.id.to_string(),
            handle: user.handle,
            display_name: user.display_name,
            avatar_url: user.avatar_url,
            bio: user.bio,
            created_at: rfc3339(user.created_at),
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
) -> Result<(StatusCode, Json<ApiResponse<AuthResponse>>), ApiError> {
    domain::validators::validate_handle(&payload.handle)?;
    domain::validators::validate_display_name(&payload.display_name)?;
    domain::validators::validate_password(&payload.password)?;
    if let Some(ref bio) = payload.bio {
        domain::validators::validate_bio(bio)?;
    }

    if state.user_repo.find_by_handle(&payload.handle).await?.is_some() {
        return Err(AppError::conflict("Handle already exists").into());
    }

    let pw_hash = state.auth_service.hash_password(&payload.password)?;

    let user = User {
        id: UserId::new(),
        handle: payload.handle,
        display_name: payload.display_name,
        avatar_url: None,
        bio: payload.bio,
        pw_hash: Some(pw_hash),
        created_at: OffsetDateTime::now_utc(),
    };

    // A concurrent signup with the same handle surfaces here as a conflict.
    state.user_repo.create(&user).await.map_err(|e| match e {
        AppError::Conflict(_) => AppError::conflict("Handle already exists"),
        other => other,
    })?;

    let token = state
        .auth_service
        .generate_token(user.id, state.config.jwt_expiry_hours)?;

    let _ = state
        .email_service
        .send_welcome_email(&user.handle, &user.display_name)
        .await;

    let response = AuthResponse { token, user: user.into() };
    Ok((StatusCode::CREATED, Json(ApiResponse::new(response))))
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
) -> ApiResult<AuthResponse> {
    let invalid = || AppError::authentication("Invalid handle or password");

    let user = state
        .user_repo
        .find_by_handle(&payload.handle)
        .await?
        .ok_or_else(invalid)?;

    let pw_hash = user.pw_hash.as_deref().ok_or_else(invalid)?;
    if !state.auth_service.verify_password(&payload.password, pw_hash)? {
        return Err(invalid().into());
    }

    let token = state
        .auth_service
        .generate_token(user.id, state.config.jwt_expiry_hours)?;

    Ok(Json(ApiResponse::new(AuthResponse { token, user: user.into() })))
}

#[utoipa::path(
    get,
    path = "/me",
    responses(
        (status = 200, description = "Current user info", body = UserResponse),
        (status = 401, description = "Unauthorized"),
    ),
    security(("bearer_auth" = [])),
    tag = "auth"
)]
pub async fn me(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
) -> ApiResult<UserResponse> {
    let user = state
        .user_repo
        .find_by_id(user_id)
        .await?
        .ok_or_else(|| AppError::not_found("User"))?;

    Ok(Json(ApiResponse::new(user.into())))
}
