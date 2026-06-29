use crate::{
    app::AppState,
    error::{ApiError, ApiResult},
    extractors::{verify_admin_token, AdminGuard, AdminUserInfo},
    response::ApiResponse,
};
use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

const ADMIN_SCOPES: &[&str] = &["openid", "profile", "email", "security_level"];

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/config", get(get_admin_auth_config))
        .route("/exchange", post(exchange_admin_code))
        .route("/me", get(get_admin_me))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminAuthConfigResponse {
    pub oauth_base_url: String,
    pub client_id: String,
    pub redirect_uri: Option<String>,
    pub scopes: Vec<String>,
    pub min_security_level: i32,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AdminTokenExchangeRequest {
    pub code: String,
    pub redirect_uri: String,
}

#[derive(Debug, Deserialize)]
struct OidcTokenResponse {
    access_token: String,
    token_type: Option<String>,
    expires_in: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminTokenExchangeResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: Option<i64>,
    pub user: AdminUserInfo,
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/auth/config",
    responses((status = 200, description = "管理端 OpenOIDC 配置", body = ApiResponse<AdminAuthConfigResponse>))
)]
pub(crate) async fn get_admin_auth_config(
    State(state): State<AppState>,
) -> ApiResult<Json<ApiResponse<AdminAuthConfigResponse>>> {
    let client_id = state
        .config
        .oauth_client_id
        .clone()
        .ok_or_else(|| ApiError::Forbidden("OpenOIDC Client ID 未配置".to_string()))?;
    Ok(Json(ApiResponse::success(AdminAuthConfigResponse {
        oauth_base_url: state.config.oauth_base_url.clone(),
        client_id,
        redirect_uri: state.config.oauth_redirect_uri.clone(),
        scopes: ADMIN_SCOPES.iter().map(|scope| scope.to_string()).collect(),
        min_security_level: state.config.admin_min_security_level,
    })))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/auth/exchange",
    request_body = AdminTokenExchangeRequest,
    responses(
        (status = 200, description = "管理端授权码交换结果", body = ApiResponse<AdminTokenExchangeResponse>),
        (status = 401, description = "OpenOIDC 授权失败", body = crate::response::ErrorResponse),
        (status = 403, description = "信任等级不足", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn exchange_admin_code(
    State(state): State<AppState>,
    Json(request): Json<AdminTokenExchangeRequest>,
) -> ApiResult<Json<ApiResponse<AdminTokenExchangeResponse>>> {
    let code = request.code.trim();
    let redirect_uri = request.redirect_uri.trim();
    if code.is_empty() || redirect_uri.is_empty() {
        return Err(ApiError::BadRequest("缺少授权码或回调地址".to_string()));
    }
    if let Some(configured_redirect_uri) = state.config.oauth_redirect_uri.as_deref() {
        if configured_redirect_uri != redirect_uri {
            return Err(ApiError::BadRequest(
                "回调地址与服务端配置不一致".to_string(),
            ));
        }
    } else if !redirect_uri.ends_with("/admin/callback") {
        return Err(ApiError::BadRequest(
            "回调地址必须指向 /admin/callback".to_string(),
        ));
    }

    let client_id = state
        .config
        .oauth_client_id
        .as_deref()
        .ok_or_else(|| ApiError::Forbidden("OpenOIDC Client ID 未配置".to_string()))?;
    let token_url = format!("{}/oauth2/token", state.config.oauth_base_url);
    let mut form = vec![
        ("grant_type", "authorization_code".to_string()),
        ("code", code.to_string()),
        ("redirect_uri", redirect_uri.to_string()),
        ("client_id", client_id.to_string()),
    ];
    if let Some(client_secret) = state.config.oauth_client_secret.as_deref() {
        form.push(("client_secret", client_secret.to_string()));
    }

    let response = reqwest::Client::new()
        .post(token_url)
        .form(&form)
        .send()
        .await
        .map_err(|_| ApiError::Unauthorized("OpenOIDC 授权码交换失败".to_string()))?;
    if !response.status().is_success() {
        return Err(ApiError::Unauthorized(
            "OpenOIDC 授权码无效或已过期".to_string(),
        ));
    }

    let token = response
        .json::<OidcTokenResponse>()
        .await
        .map_err(|_| ApiError::Unauthorized("OpenOIDC Token 响应解析失败".to_string()))?;
    let user = verify_admin_token(&state, &token.access_token).await?;

    Ok(Json(ApiResponse::success(AdminTokenExchangeResponse {
        access_token: token.access_token,
        token_type: token.token_type.unwrap_or_else(|| "Bearer".to_string()),
        expires_in: token.expires_in,
        user,
    })))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/auth/me",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "当前管理端用户", body = ApiResponse<AdminUserInfo>),
        (status = 401, description = "OpenOIDC Token 无效", body = crate::response::ErrorResponse),
        (status = 403, description = "信任等级不足", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn get_admin_me(guard: AdminGuard) -> ApiResult<Json<ApiResponse<AdminUserInfo>>> {
    Ok(Json(ApiResponse::success(guard.user)))
}
