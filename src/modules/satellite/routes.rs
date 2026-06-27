use crate::{
    app::AppState,
    error::ApiResult,
    extractors::AdminGuard,
    response::{ApiResponse, PageData},
};
use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};
use uuid::Uuid;

use super::{
    models::{
        SatelliteDetail, SatelliteItem, SatelliteQuery, SatelliteSyncResult, SatelliteSyncStatus,
        SatelliteUpdatesQuery,
    },
    service,
};

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_satellites))
        .route("/updates", get(list_satellite_updates))
        .route("/sync-status", get(get_sync_status))
        .route("/{id}", get(get_satellite_detail))
}

pub fn admin_router() -> Router<AppState> {
    Router::new().route("/sync", post(sync_satellites))
}

#[utoipa::path(
    get,
    path = "/api/v1/satellites",
    params(SatelliteQuery),
    responses(
        (status = 200, description = "卫星列表", body = ApiResponse<PageData<SatelliteItem>>),
        (status = 400, description = "参数错误", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn list_satellites(
    State(state): State<AppState>,
    Query(query): Query<SatelliteQuery>,
) -> ApiResult<Json<ApiResponse<PageData<SatelliteItem>>>> {
    let data = service::list_satellites(&state, query).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/satellites/updates",
    params(SatelliteUpdatesQuery),
    responses(
        (status = 200, description = "卫星增量", body = ApiResponse<PageData<SatelliteItem>>),
        (status = 400, description = "参数错误", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn list_satellite_updates(
    State(state): State<AppState>,
    Query(query): Query<SatelliteUpdatesQuery>,
) -> ApiResult<Json<ApiResponse<PageData<SatelliteItem>>>> {
    let data = service::list_satellite_updates(&state, query).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/satellites/{id}",
    params(("id" = Uuid, Path, description = "卫星 ID")),
    responses(
        (status = 200, description = "卫星详情", body = ApiResponse<SatelliteDetail>),
        (status = 404, description = "卫星不存在", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn get_satellite_detail(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<SatelliteDetail>>> {
    let data = service::get_satellite_detail(&state, id).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/satellites/sync-status",
    responses(
        (status = 200, description = "卫星同步状态", body = ApiResponse<Option<SatelliteSyncStatus>>)
    )
)]
pub(crate) async fn get_sync_status(
    State(state): State<AppState>,
) -> ApiResult<Json<ApiResponse<Option<SatelliteSyncStatus>>>> {
    let data = service::latest_sync_status(&state).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/satellites/sync",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "触发卫星同步", body = ApiResponse<SatelliteSyncResult>),
        (status = 401, description = "管理 Token 无效", body = crate::response::ErrorResponse),
        (status = 409, description = "同步正在运行", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn sync_satellites(
    State(state): State<AppState>,
    _guard: AdminGuard,
) -> ApiResult<Json<ApiResponse<SatelliteSyncResult>>> {
    let data = service::sync_satellites(&state).await?;
    Ok(Json(ApiResponse::success(data)))
}
