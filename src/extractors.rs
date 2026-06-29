use crate::{app::AppState, error::ApiError};
use axum::{
    extract::{FromRef, FromRequestParts},
    http::{header, request::Parts},
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub id: Uuid,
}

#[derive(Debug, Deserialize)]
struct TokenClaims {
    sub: Option<String>,
    user_id: Option<String>,
    email: Option<String>,
    name: Option<String>,
    display_name: Option<String>,
    picture: Option<String>,
    avatar_url: Option<String>,
}

impl<S> FromRequestParts<S> for CurrentUser
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app_state = AppState::from_ref(state);
        let auth = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        let token = auth.strip_prefix("Bearer ").unwrap_or_default().trim();
        if token.is_empty() {
            return Err(ApiError::Unauthorized("缺少认证 Token".to_string()));
        }

        let claims = decode_unverified_claims(token);
        let subject = claims
            .as_ref()
            .and_then(|claims| claims.sub.clone().or_else(|| claims.user_id.clone()))
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| opaque_subject(token));
        let email = claims.as_ref().and_then(|claims| claims.email.clone());
        let display_name = claims
            .as_ref()
            .and_then(|claims| claims.display_name.clone().or_else(|| claims.name.clone()));
        let avatar_url = claims
            .as_ref()
            .and_then(|claims| claims.avatar_url.clone().or_else(|| claims.picture.clone()));

        let id = sqlx::query_scalar::<_, Uuid>(
            r#"
            INSERT INTO users (oauth_user_id, email, display_name, avatar_url)
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (oauth_user_id)
            DO UPDATE SET
                email = COALESCE(EXCLUDED.email, users.email),
                display_name = COALESCE(EXCLUDED.display_name, users.display_name),
                avatar_url = COALESCE(EXCLUDED.avatar_url, users.avatar_url),
                updated_at = now()
            RETURNING id
            "#,
        )
        .bind(subject)
        .bind(email)
        .bind(display_name)
        .bind(avatar_url)
        .fetch_one(&app_state.pool)
        .await?;

        Ok(Self { id })
    }
}

fn decode_unverified_claims(token: &str) -> Option<TokenClaims> {
    let payload = token.split('.').nth(1)?;
    let decoded = URL_SAFE_NO_PAD.decode(payload).ok()?;
    serde_json::from_slice(&decoded).ok()
}

fn opaque_subject(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    format!("opaque:{digest:x}")
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
pub struct AdminUserInfo {
    pub sub: String,
    pub email: Option<String>,
    pub name: Option<String>,
    pub avatar_url: Option<String>,
    pub picture: Option<String>,
    #[serde(default)]
    pub security_level: i32,
}

pub struct AdminGuard {
    pub user: AdminUserInfo,
}

impl<S> FromRequestParts<S> for AdminGuard
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app_state = AppState::from_ref(state);
        let auth = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        let token = auth.strip_prefix("Bearer ").unwrap_or_default().trim();

        let user = verify_admin_token(&app_state, token).await?;

        Ok(Self { user })
    }
}

pub async fn verify_admin_token(
    app_state: &AppState,
    token: &str,
) -> Result<AdminUserInfo, ApiError> {
    if token.is_empty() {
        return Err(ApiError::Unauthorized("缺少 OpenOIDC Token".to_string()));
    }

    let userinfo_url = format!("{}/oauth2/userinfo", app_state.config.oauth_base_url);
    let response = reqwest::Client::new()
        .get(userinfo_url)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|_| ApiError::Unauthorized("OpenOIDC Token 校验失败".to_string()))?;
    if !response.status().is_success() {
        return Err(ApiError::Unauthorized(
            "OpenOIDC Token 无效或已过期".to_string(),
        ));
    }

    let user = response
        .json::<AdminUserInfo>()
        .await
        .map_err(|_| ApiError::Unauthorized("OpenOIDC 用户信息解析失败".to_string()))?;
    if user.security_level < app_state.config.admin_min_security_level {
        return Err(ApiError::Forbidden(format!(
            "当前账号信任等级不足，需要 Lv{}",
            app_state.config.admin_min_security_level
        )));
    }
    Ok(user)
}

impl FromRef<AppState> for Arc<crate::config::Config> {
    fn from_ref(input: &AppState) -> Self {
        input.config.clone()
    }
}
