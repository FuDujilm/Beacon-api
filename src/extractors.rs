use crate::{app::AppState, error::ApiError};
use axum::{
    extract::{FromRef, FromRequestParts},
    http::{header, request::Parts},
};
use std::sync::Arc;

pub struct AdminGuard;

impl<S> FromRequestParts<S> for AdminGuard
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app_state = AppState::from_ref(state);
        let Some(expected) = app_state.config.admin_bootstrap_token.as_deref() else {
            return Err(ApiError::Forbidden("管理 Token 未配置".to_string()));
        };

        let auth = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        let token = auth.strip_prefix("Bearer ").unwrap_or_default();

        if token != expected {
            return Err(ApiError::Unauthorized("管理 Token 无效".to_string()));
        }

        Ok(Self)
    }
}

impl FromRef<AppState> for Arc<crate::config::Config> {
    fn from_ref(input: &AppState) -> Self {
        input.config.clone()
    }
}
