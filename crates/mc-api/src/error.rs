use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("invalid address: {0}")]
    InvalidAddress(String),

    #[error("DNS resolution failed: {0}")]
    DnsFailure(String),

    #[error("server offline: {0}")]
    ServerOffline(String),

    #[error("request timed out")]
    Timeout,

    /// Mojang refuse nos requêtes pour un moment : ce n'est ni une erreur interne ni la
    /// limite de l'appelant.
    #[error("Mojang API is rate limiting MC Info, retry in a moment")]
    UpstreamRateLimited,

    #[error("internal error: {0}")]
    Internal(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("internal error: {0}")]
    InternalError(String),

    #[error("unauthorized")]
    Unauthorized,

    #[error("forbidden: {0}")]
    Forbidden(String),
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
    message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_code) = match &self {
            ApiError::InvalidAddress(_) => (StatusCode::BAD_REQUEST, "invalid_address"),
            ApiError::DnsFailure(_) => (StatusCode::UNPROCESSABLE_ENTITY, "dns_resolution_failed"),
            ApiError::ServerOffline(_) => (StatusCode::OK, "server_offline"), // 200 with online: false
            ApiError::Timeout => (StatusCode::GATEWAY_TIMEOUT, "timeout"),
            ApiError::UpstreamRateLimited => {
                (StatusCode::SERVICE_UNAVAILABLE, "mojang_rate_limited")
            }
            ApiError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal_error"),
            ApiError::NotFound(_) => (StatusCode::NOT_FOUND, "not_found"),
            ApiError::InternalError(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal_error"),
            ApiError::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized"),
            ApiError::Forbidden(_) => (StatusCode::FORBIDDEN, "forbidden"),
        };

        let message = match &self {
            ApiError::Internal(msg) | ApiError::InternalError(msg) => {
                tracing::error!("internal error: {msg}");
                "An internal error occurred".to_string()
            }
            _ => self.to_string(),
        };

        let body = ErrorResponse {
            error: error_code.to_string(),
            message,
        };

        let mut response = (status, axum::Json(body)).into_response();
        if matches!(self, ApiError::UpstreamRateLimited) {
            response.headers_mut().insert(
                axum::http::header::RETRY_AFTER,
                axum::http::HeaderValue::from_static("30"),
            );
        }
        response
    }
}

impl From<mc_mojang::MojangError> for ApiError {
    fn from(err: mc_mojang::MojangError) -> Self {
        match err {
            mc_mojang::MojangError::PlayerNotFound(who) => {
                ApiError::NotFound(format!("player not found: {who}"))
            }
            mc_mojang::MojangError::InvalidUsername(msg) => ApiError::InvalidAddress(msg),
            mc_mojang::MojangError::RateLimited => ApiError::UpstreamRateLimited,
            other => ApiError::Internal(other.to_string()),
        }
    }
}

impl From<mc_skin::SkinError> for ApiError {
    fn from(err: mc_skin::SkinError) -> Self {
        ApiError::Internal(err.to_string())
    }
}

impl From<mc_protocol::McProtocolError> for ApiError {
    fn from(err: mc_protocol::McProtocolError) -> Self {
        match err {
            mc_protocol::McProtocolError::ConnectionRefused(addr) => ApiError::ServerOffline(addr),
            mc_protocol::McProtocolError::Timeout(_) => ApiError::Timeout,
            mc_protocol::McProtocolError::DnsFailure(msg) => ApiError::DnsFailure(msg),
            mc_protocol::McProtocolError::InvalidResponse(msg) => {
                ApiError::Internal(format!("invalid response: {msg}"))
            }
            other => ApiError::Internal(other.to_string()),
        }
    }
}
