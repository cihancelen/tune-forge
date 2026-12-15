use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use common::{ApiResponse, AppError};
use serde_json::json;

/// Wraps `AppError` so it can be returned from handlers as a JSON error body.
#[derive(Debug)]
pub struct ApiError(pub AppError);

pub type ApiResult<T> = Result<Json<ApiResponse<T>>, ApiError>;

impl From<AppError> for ApiError {
    fn from(error: AppError) -> Self {
        Self(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self.0 {
            AppError::Validation(message) => (StatusCode::BAD_REQUEST, message),
            AppError::Authentication(message) => (StatusCode::UNAUTHORIZED, message),
            AppError::Authorization(message) => (StatusCode::FORBIDDEN, message),
            AppError::NotFound(resource) => (StatusCode::NOT_FOUND, format!("{resource} not found")),
            AppError::Conflict(message) => (StatusCode::CONFLICT, message),
            AppError::Payment(message) => {
                tracing::error!("Payment error: {message}");
                (StatusCode::BAD_GATEWAY, "Payment provider error".to_string())
            }
            // Internal details are logged, not sent to the client.
            other => {
                tracing::error!("{other}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string())
            }
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}
