use crate::{
    app::AppState,
    error::ApiResult,
    extractors::AdminGuard,
    response::{ApiResponse, PageData},
};
use axum::{
    extract::{Path, Query, State},
    routing::{delete, get, post},
    Json, Router,
};
use serde_json::Value;
use uuid::Uuid;

use super::{
    models::{
        AdminEventItem, AdminEventQuery, ExamQuery, ExamSourceItem, FeedDetail, FeedItem,
        FeedQuery, FeedUpdatesQuery, LlmSettingsResponse, ReviewEventRequest, SyncResult,
        TestLlmRequest, TestLlmResponse, UpdateLlmSettingsRequest,
    },
    service,
};

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/feed", get(list_feed))
        .route("/feed/updates", get(list_feed_updates))
        .route("/feed/{id}", get(get_feed_detail))
        .route("/exams", get(list_exams))
        .route("/exams/updates", get(list_exam_updates))
        .route("/exams/{id}", get(get_exam_detail))
}

pub fn admin_router() -> Router<AppState> {
    Router::new()
        .route("/exam-sources", get(list_sources))
        .route("/exam-sources/{id}/sync", post(sync_source))
        .route("/events", get(list_admin_events))
        .route("/events/{id}", delete(delete_event))
        .route("/events/{id}/review", axum::routing::patch(review_event))
        .route(
            "/settings/llm",
            get(get_llm_settings).put(update_llm_settings),
        )
        .route("/settings/llm/test", post(test_llm_settings))
}

#[utoipa::path(
    get,
    path = "/api/v1/discovery/feed",
    params(FeedQuery),
    responses(
        (status = 200, description = "资讯流列表", body = ApiResponse<PageData<FeedItem>>),
        (status = 400, description = "参数错误", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn list_feed(
    State(state): State<AppState>,
    Query(query): Query<FeedQuery>,
) -> ApiResult<Json<ApiResponse<PageData<FeedItem>>>> {
    let data = service::list_feed(&state, query).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/discovery/feed/updates",
    params(FeedUpdatesQuery),
    responses(
        (status = 200, description = "资讯流增量", body = ApiResponse<PageData<FeedItem>>),
        (status = 400, description = "参数错误", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn list_feed_updates(
    State(state): State<AppState>,
    Query(query): Query<FeedUpdatesQuery>,
) -> ApiResult<Json<ApiResponse<PageData<FeedItem>>>> {
    let data = service::list_feed_updates(&state, query).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/discovery/feed/{id}",
    params(("id" = Uuid, Path, description = "资讯 ID")),
    responses(
        (status = 200, description = "资讯详情", body = ApiResponse<FeedDetail>),
        (status = 404, description = "资讯不存在或未发布", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn get_feed_detail(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<FeedDetail>>> {
    let data = service::get_feed_detail(&state, id).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/discovery/exams",
    params(ExamQuery),
    responses(
        (status = 200, description = "考试安排列表", body = ApiResponse<PageData<FeedItem>>),
        (status = 400, description = "参数错误", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn list_exams(
    State(state): State<AppState>,
    Query(query): Query<ExamQuery>,
) -> ApiResult<Json<ApiResponse<PageData<FeedItem>>>> {
    let data = service::list_exams(&state, query).await?;
    Ok(Json(ApiResponse::success(data)))
}

pub(crate) async fn list_exam_updates(
    State(state): State<AppState>,
    Query(mut query): Query<FeedUpdatesQuery>,
) -> ApiResult<Json<ApiResponse<PageData<FeedItem>>>> {
    query.content_type = Some("exam_info".to_string());
    let data = service::list_feed_updates(&state, query).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/discovery/exams/{id}",
    params(("id" = Uuid, Path, description = "考试安排 ID")),
    responses(
        (status = 200, description = "考试安排详情", body = ApiResponse<FeedDetail>),
        (status = 404, description = "考试安排不存在或未发布", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn get_exam_detail(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiResponse<FeedDetail>>> {
    let data = service::get_exam_detail(&state, id).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/discovery/exam-sources",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "来源列表", body = ApiResponse<Vec<ExamSourceItem>>),
        (status = 401, description = "管理 Token 无效", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn list_sources(
    State(state): State<AppState>,
    _guard: AdminGuard,
) -> ApiResult<Json<ApiResponse<Vec<ExamSourceItem>>>> {
    let data = service::list_sources(&state).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/discovery/events",
    params(AdminEventQuery),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "管理端资讯列表", body = ApiResponse<PageData<AdminEventItem>>),
        (status = 401, description = "管理 Token 无效", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn list_admin_events(
    State(state): State<AppState>,
    Query(query): Query<AdminEventQuery>,
    _guard: AdminGuard,
) -> ApiResult<Json<ApiResponse<PageData<AdminEventItem>>>> {
    let data = service::list_admin_events(&state, query).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/admin/discovery/events/{id}/review",
    params(("id" = Uuid, Path, description = "资讯 ID")),
    request_body = ReviewEventRequest,
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "审核资讯", body = ApiResponse<AdminEventItem>),
        (status = 404, description = "资讯不存在", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn review_event(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    _guard: AdminGuard,
    Json(request): Json<ReviewEventRequest>,
) -> ApiResult<Json<ApiResponse<AdminEventItem>>> {
    let data = service::review_event(&state, id, request).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/admin/discovery/events/{id}",
    params(("id" = Uuid, Path, description = "资讯 ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "删除资讯", body = ApiResponse<Value>),
        (status = 404, description = "资讯不存在", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn delete_event(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    _guard: AdminGuard,
) -> ApiResult<Json<ApiResponse<Value>>> {
    service::delete_event(&state, id).await?;
    Ok(Json(ApiResponse::success(Value::Null)))
}

#[utoipa::path(
    get,
    path = "/api/v1/admin/discovery/settings/llm",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "LLM 配置", body = ApiResponse<LlmSettingsResponse>))
)]
pub(crate) async fn get_llm_settings(
    State(state): State<AppState>,
    _guard: AdminGuard,
) -> ApiResult<Json<ApiResponse<LlmSettingsResponse>>> {
    let data = service::get_llm_settings(&state).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    put,
    path = "/api/v1/admin/discovery/settings/llm",
    request_body = UpdateLlmSettingsRequest,
    security(("bearer_auth" = [])),
    responses((status = 200, description = "保存 LLM 配置", body = ApiResponse<LlmSettingsResponse>))
)]
pub(crate) async fn update_llm_settings(
    State(state): State<AppState>,
    _guard: AdminGuard,
    Json(request): Json<UpdateLlmSettingsRequest>,
) -> ApiResult<Json<ApiResponse<LlmSettingsResponse>>> {
    let data = service::update_llm_settings(&state, request).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/discovery/settings/llm/test",
    request_body = TestLlmRequest,
    security(("bearer_auth" = [])),
    responses((status = 200, description = "测试 LLM 配置", body = ApiResponse<TestLlmResponse>))
)]
pub(crate) async fn test_llm_settings(
    State(state): State<AppState>,
    _guard: AdminGuard,
    Json(request): Json<TestLlmRequest>,
) -> ApiResult<Json<ApiResponse<TestLlmResponse>>> {
    let data = service::test_llm_settings(&state, request).await?;
    Ok(Json(ApiResponse::success(data)))
}

#[utoipa::path(
    post,
    path = "/api/v1/admin/discovery/exam-sources/{id}/sync",
    params(("id" = Uuid, Path, description = "来源 ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "触发来源同步", body = ApiResponse<SyncResult>),
        (status = 401, description = "管理 Token 无效", body = crate::response::ErrorResponse)
    )
)]
pub(crate) async fn sync_source(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    _guard: AdminGuard,
) -> ApiResult<Json<ApiResponse<SyncResult>>> {
    let data = service::sync_source(&state, id).await?;
    Ok(Json(ApiResponse::success(data)))
}
