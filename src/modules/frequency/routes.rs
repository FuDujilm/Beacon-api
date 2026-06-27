use crate::{
    app::AppState,
    error::ApiResult,
    response::{ApiResponse, PageData},
};
use axum::{extract::Query, routing::get, Json, Router};

use super::{
    models::{FrequencyAllocationItem, FrequencyAllocationQuery},
    service,
};

pub fn public_router() -> Router<AppState> {
    Router::new().route("/allocations", get(list_allocations))
}

#[utoipa::path(
    get,
    path = "/api/v1/frequency/allocations",
    params(FrequencyAllocationQuery),
    responses(
        (status = 200, description = "无线电频率划分表", body = ApiResponse<PageData<FrequencyAllocationItem>>),
        (status = 400, description = "参数错误", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn list_allocations(
    Query(query): Query<FrequencyAllocationQuery>,
) -> ApiResult<Json<ApiResponse<PageData<FrequencyAllocationItem>>>> {
    let data = service::list_allocations(query)?;
    Ok(Json(ApiResponse::success(data)))
}
