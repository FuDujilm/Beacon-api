use crate::{
    app::AppState,
    error::ApiResult,
    extractors::CurrentUser,
    response::{ApiResponse, PageData},
};
use axum::{
    extract::{Path, Query, State},
    routing::{get, patch, post},
    Json, Router,
};
use uuid::Uuid;

use super::{
    models::{
        AdifImportRequest, AdifImportResult, DynamicQslLinkRequest, ManualConfirmRequest,
        QslLinkResponse, QslPublicPage, QslPublicQuery, QslReceiptRequest, QslReceiptResult,
        QsoConfirmPublicPage, QsoConfirmPublicRequest, QsoConfirmPublicResult, QsoConfirmRequest,
        QsoConfirmResult, QsoLogItem, QsoLogQuery, QsoLogRequest, QsoLogUpdateRequest,
        QsoSyncRequest, QsoSyncResult, QuickQsoParseRequest, QuickQsoParseResult,
        UserNotificationItem,
    },
    service,
};

pub fn qso_router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_qso_logs).post(create_qso_log))
        .route("/sync", post(sync_qso_logs))
        .route("/import/adif", post(import_adif))
        .route("/export/adif", get(export_adif))
        .route("/quick-parse", post(quick_parse_qso))
        .route("/notifications", get(list_notifications))
        .route("/{id}", patch(update_qso_log).delete(delete_qso_log))
        .route("/{id}/qso-confirmation", post(confirm_qso_log))
        .route(
            "/{id}/qso-confirmation/manual",
            post(manually_confirm_qso_log),
        )
        .route("/{id}/qsl/manual-receipt", post(manually_receive_qsl))
        .route("/{id}/qsl/static-link", post(create_static_qsl_link))
        .route("/qsl/dynamic-link", post(upsert_dynamic_qsl_link))
}

pub fn qso_confirmation_router() -> Router<AppState> {
    Router::new()
        .route("/{token}", get(get_qso_confirmation_page))
        .route("/{token}/confirm", post(confirm_qso_by_public_link))
}

pub fn qsl_router() -> Router<AppState> {
    Router::new()
        .route("/static/{token}", get(get_static_qsl_page))
        .route("/static/{token}/receipt", post(confirm_static_qsl))
        .route("/dynamic/{token}", get(get_dynamic_qsl_page))
        .route("/dynamic/{token}/receipt", post(confirm_dynamic_qsl))
}

#[utoipa::path(
    get,
    path = "/api/v1/qso-logs",
    security(("bearer_auth" = [])),
    params(QsoLogQuery),
    responses((status = 200, description = "通联日志列表", body = ApiResponse<PageData<QsoLogItem>>))
)]
pub(crate) async fn list_qso_logs(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(query): Query<QsoLogQuery>,
) -> ApiResult<Json<ApiResponse<PageData<QsoLogItem>>>> {
    let data = service::list_qso_logs(&state, user.id, query).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/qso-logs",
    security(("bearer_auth" = [])),
    request_body = QsoLogRequest,
    responses((status = 200, description = "创建通联日志", body = ApiResponse<QsoLogItem>))
)]
pub(crate) async fn create_qso_log(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(request): Json<QsoLogRequest>,
) -> ApiResult<Json<ApiResponse<QsoLogItem>>> {
    let data = service::create_qso_log(&state, user.id, request).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/qso-logs/{id}",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "通联日志 ID")),
    request_body = QsoLogUpdateRequest,
    responses((status = 200, description = "更新通联日志", body = ApiResponse<QsoLogItem>))
)]
pub(crate) async fn update_qso_log(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(request): Json<QsoLogUpdateRequest>,
) -> ApiResult<Json<ApiResponse<QsoLogItem>>> {
    let data = service::update_qso_log(&state, user.id, id, request).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/qso-logs/{id}",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "通联日志 ID")),
    responses((status = 200, description = "删除通联日志", body = ApiResponse<serde_json::Value>))
)]
pub(crate) async fn delete_qso_log(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<serde_json::Value>>> {
    service::delete_qso_log(&state, user.id, id).await?;
    Ok(Json(ApiResponse::success(serde_json::Value::Null)))
}

#[utoipa::path(
    post,
    path = "/api/v1/qso-logs/{id}/qso-confirmation",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "通联日志 ID")),
    request_body = QsoConfirmRequest,
    responses((status = 200, description = "确认 QSO 通联", body = ApiResponse<QsoConfirmResult>))
)]
pub(crate) async fn confirm_qso_log(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(request): Json<QsoConfirmRequest>,
) -> ApiResult<Json<ApiResponse<QsoConfirmResult>>> {
    let data = service::confirm_qso_log(&state, user.id, id, request).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/qso-logs/{id}/qso-confirmation/manual",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "通联日志 ID")),
    request_body = ManualConfirmRequest,
    responses((status = 200, description = "手动确认 QSO 通联", body = ApiResponse<QsoLogItem>))
)]
pub(crate) async fn manually_confirm_qso_log(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(request): Json<ManualConfirmRequest>,
) -> ApiResult<Json<ApiResponse<QsoLogItem>>> {
    let data = service::manually_confirm_qso_log(&state, user.id, id, request).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/qso-logs/{id}/qsl/manual-receipt",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "通联日志 ID")),
    request_body = ManualConfirmRequest,
    responses((status = 200, description = "手动标记 QSL 收妥", body = ApiResponse<QsoLogItem>))
)]
pub(crate) async fn manually_receive_qsl(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(request): Json<ManualConfirmRequest>,
) -> ApiResult<Json<ApiResponse<QsoLogItem>>> {
    let data = service::manually_receive_qsl(&state, user.id, id, request).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/qso-logs/notifications",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "当前用户通知", body = ApiResponse<Vec<UserNotificationItem>>))
)]
pub(crate) async fn list_notifications(
    State(state): State<AppState>,
    user: CurrentUser,
) -> ApiResult<Json<ApiResponse<Vec<UserNotificationItem>>>> {
    let data = service::list_user_notifications(&state, user.id).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/qso-logs/sync",
    security(("bearer_auth" = [])),
    request_body = QsoSyncRequest,
    responses((status = 200, description = "同步通联日志", body = ApiResponse<QsoSyncResult>))
)]
pub(crate) async fn sync_qso_logs(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(request): Json<QsoSyncRequest>,
) -> ApiResult<Json<ApiResponse<QsoSyncResult>>> {
    let data = service::sync_qso_logs(&state, user.id, request).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/qso-logs/import/adif",
    security(("bearer_auth" = [])),
    request_body = AdifImportRequest,
    responses((status = 200, description = "导入 ADIF", body = ApiResponse<AdifImportResult>))
)]
pub(crate) async fn import_adif(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(request): Json<AdifImportRequest>,
) -> ApiResult<Json<ApiResponse<AdifImportResult>>> {
    let data = service::import_adif(&state, user.id, request).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/qso-logs/export/adif",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "导出 ADIF", body = ApiResponse<String>))
)]
pub(crate) async fn export_adif(
    State(state): State<AppState>,
    user: CurrentUser,
) -> ApiResult<Json<ApiResponse<String>>> {
    let data = service::export_adif(&state, user.id).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/qso-logs/quick-parse",
    security(("bearer_auth" = [])),
    request_body = QuickQsoParseRequest,
    responses((status = 200, description = "快速解析通联文本", body = ApiResponse<QuickQsoParseResult>))
)]
pub(crate) async fn quick_parse_qso(
    Json(request): Json<QuickQsoParseRequest>,
) -> ApiResult<Json<ApiResponse<QuickQsoParseResult>>> {
    let data = service::parse_quick_qso(request)?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/qso-logs/{id}/qsl/static-link",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "通联日志 ID")),
    responses((status = 200, description = "创建静态 QSL 收妥链接", body = ApiResponse<QslLinkResponse>))
)]
pub(crate) async fn create_static_qsl_link(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<QslLinkResponse>>> {
    let data = service::create_static_qsl_link(&state, user.id, id).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/qso-logs/qsl/dynamic-link",
    security(("bearer_auth" = [])),
    request_body = DynamicQslLinkRequest,
    responses((status = 200, description = "创建或更新动态 QSL 收妥链接", body = ApiResponse<QslLinkResponse>))
)]
pub(crate) async fn upsert_dynamic_qsl_link(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(request): Json<DynamicQslLinkRequest>,
) -> ApiResult<Json<ApiResponse<QslLinkResponse>>> {
    let data = service::upsert_dynamic_qsl_link(&state, user.id, request).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/qsl/static/{token}",
    params(("token" = String, Path, description = "QSL 链接 Token")),
    responses((status = 200, description = "静态 QSL 页面数据", body = ApiResponse<QslPublicPage>))
)]
pub(crate) async fn get_static_qsl_page(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> ApiResult<Json<ApiResponse<QslPublicPage>>> {
    let data = service::get_static_qsl_page(&state, token).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/qsl/dynamic/{token}",
    params(
        ("token" = String, Path, description = "QSL 链接 Token"),
        QslPublicQuery
    ),
    responses((status = 200, description = "动态 QSL 页面数据", body = ApiResponse<QslPublicPage>))
)]
pub(crate) async fn get_dynamic_qsl_page(
    State(state): State<AppState>,
    Path(token): Path<String>,
    Query(query): Query<QslPublicQuery>,
) -> ApiResult<Json<ApiResponse<QslPublicPage>>> {
    let data = service::get_dynamic_qsl_page(&state, token, query.verifier_code).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/qsl/static/{token}/receipt",
    params(("token" = String, Path, description = "QSL 链接 Token")),
    request_body = QslReceiptRequest,
    responses((status = 200, description = "确认静态 QSL 收妥", body = ApiResponse<QslReceiptResult>))
)]
pub(crate) async fn confirm_static_qsl(
    State(state): State<AppState>,
    Path(token): Path<String>,
    Json(request): Json<QslReceiptRequest>,
) -> ApiResult<Json<ApiResponse<QslReceiptResult>>> {
    let data = service::confirm_static_qsl(&state, token, request).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/qsl/dynamic/{token}/receipt",
    params(("token" = String, Path, description = "QSL 链接 Token")),
    request_body = QslReceiptRequest,
    responses((status = 200, description = "确认动态 QSL 收妥", body = ApiResponse<QslReceiptResult>))
)]
pub(crate) async fn confirm_dynamic_qsl(
    State(state): State<AppState>,
    Path(token): Path<String>,
    Json(request): Json<QslReceiptRequest>,
) -> ApiResult<Json<ApiResponse<QslReceiptResult>>> {
    let data = service::confirm_dynamic_qsl(&state, token, request).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/qso-confirmations/{token}",
    params(("token" = String, Path, description = "QSO 确认链接 Token")),
    responses((status = 200, description = "公开 QSO 确认页面数据", body = ApiResponse<QsoConfirmPublicPage>))
)]
pub(crate) async fn get_qso_confirmation_page(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> ApiResult<Json<ApiResponse<QsoConfirmPublicPage>>> {
    let data = service::get_qso_confirmation_page(&state, token).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/qso-confirmations/{token}/confirm",
    params(("token" = String, Path, description = "QSO 确认链接 Token")),
    request_body = QsoConfirmPublicRequest,
    responses((status = 200, description = "公开 QSO 确认", body = ApiResponse<QsoConfirmPublicResult>))
)]
pub(crate) async fn confirm_qso_by_public_link(
    State(state): State<AppState>,
    Path(token): Path<String>,
    Json(request): Json<QsoConfirmPublicRequest>,
) -> ApiResult<Json<ApiResponse<QsoConfirmPublicResult>>> {
    let data = service::confirm_qso_by_public_link(&state, token, request).await?;
    Ok(Json(ApiResponse::success(data)))
}
