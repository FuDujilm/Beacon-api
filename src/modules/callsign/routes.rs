use crate::{app::AppState, error::ApiResult, response::ApiResponse};
use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};

use super::{
    models::{CallsignLookupResult, QrzLookupRequest},
    service,
};

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/qrz/lookup", post(lookup_qrz))
        .route("/{callsign}", get(lookup_callsign))
}

#[utoipa::path(
    get,
    path = "/api/v1/callsigns/{callsign}",
    params(("callsign" = String, Path, description = "电台呼号")),
    responses(
        (status = 200, description = "beacon-api 呼号交换资料", body = ApiResponse<CallsignLookupResult>),
        (status = 400, description = "参数错误", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn lookup_callsign(
    Path(callsign): Path<String>,
) -> ApiResult<Json<ApiResponse<CallsignLookupResult>>> {
    let data = service::lookup_exchange_callsign(&callsign)?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/callsigns/qrz/lookup",
    request_body = QrzLookupRequest,
    responses(
        (status = 200, description = "QRZ.COM 呼号资料", body = ApiResponse<CallsignLookupResult>),
        (status = 400, description = "参数错误或 QRZ 返回错误", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn lookup_qrz(
    State(state): State<AppState>,
    Json(request): Json<QrzLookupRequest>,
) -> ApiResult<Json<ApiResponse<CallsignLookupResult>>> {
    let data = service::lookup_qrz(&state, request).await?;
    Ok(Json(ApiResponse::success(data)))
}
