use crate::response::ErrorResponse;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("{0}")]
    BadRequest(String),
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("数据库错误")]
    Database(#[from] sqlx::Error),
    #[error("抓取失败：{0}")]
    Crawl(String),
    #[error("服务器内部错误")]
    Internal(#[from] anyhow::Error),
}

impl ApiError {
    fn status_and_code(&self) -> (StatusCode, i32) {
        match self {
            Self::BadRequest(_) => (StatusCode::BAD_REQUEST, 40002),
            Self::Unauthorized(_) => (StatusCode::UNAUTHORIZED, 40100),
            Self::Forbidden(_) => (StatusCode::FORBIDDEN, 40301),
            Self::NotFound(_) => (StatusCode::NOT_FOUND, 40401),
            Self::Conflict(_) => (StatusCode::CONFLICT, 40901),
            Self::Database(_) | Self::Crawl(_) | Self::Internal(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, 50000)
            }
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code) = self.status_and_code();
        let message = self.to_string();
        tracing::warn!(status = %status, code, message = %message, error = ?self, "api error");

        (
            status,
            Json(ErrorResponse {
                code,
                message,
                details: None,
            }),
        )
            .into_response()
    }
}

pub type ApiResult<T> = Result<T, ApiError>;
