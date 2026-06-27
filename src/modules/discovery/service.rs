use crate::{
    app::AppState,
    error::{ApiError, ApiResult},
    response::PageData,
};
use chrono::{DateTime, Utc};
use serde_json::Value;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{
    crawler,
    llm::{LlmArticleExtraction, LlmArticleInput, LlmClient},
    models::{
        AdminEventItem, AdminEventQuery, ExamQuery, ExamSourceItem, FeedDetail, FeedItem,
        FeedQuery, FeedUpdatesQuery, LlmSettingsResponse, ReviewEventRequest, SyncResult,
        TestLlmRequest, TestLlmResponse, UpdateLlmSettingsRequest,
    },
    parser,
};

const DISCOVERY_DISCLAIMER: &str = "资讯由系统聚合整理，具体安排以官方原文为准。";

pub async fn list_feed(state: &AppState, query: FeedQuery) -> ApiResult<PageData<FeedItem>> {
    let (page, page_size, offset) = normalize_page(query.page, query.page_size, 20)?;
    let content_type = normalize_optional(query.content_type);
    let province = normalize_optional(query.province);
    let city = normalize_optional(query.city);
    let source_id = query.source_id;
    let source = normalize_optional(query.source).map(|value| format!("%{value}%"));
    let exam_level = normalize_optional(query.exam_level);
    let tag = normalize_optional(query.tag);
    let q = normalize_optional(query.q).map(|value| format!("%{value}%"));

    let total: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM discovery_exam_events
        WHERE review_status = 'approved'
          AND ($1::TEXT IS NULL OR content_type = $1)
          AND ($2::TEXT IS NULL OR province = $2)
          AND ($3::TEXT IS NULL OR city = $3)
          AND ($4::UUID IS NULL OR source_id = $4)
          AND ($5::TEXT IS NULL OR source_name ILIKE $5)
          AND ($6::TEXT IS NULL OR exam_level = $6 OR exam_level LIKE '%' || $6 || '%')
          AND ($7::TEXT IS NULL OR $7 = ANY(tags))
          AND ($8::TEXT IS NULL OR title ILIKE $8 OR summary ILIKE $8)
        "#,
    )
    .bind(&content_type)
    .bind(&province)
    .bind(&city)
    .bind(source_id)
    .bind(&source)
    .bind(&exam_level)
    .bind(&tag)
    .bind(&q)
    .fetch_one(&state.pool)
    .await?;

    let items = sqlx::query_as::<_, FeedItem>(
        r#"
        SELECT
            id,
            content_type,
            title,
            province,
            city,
            summary,
            source_id,
            source_name,
            source_url,
            exam_level,
            COALESCE(exam_time, registration_end, published_at, fetched_at) < now() AS is_expired,
            tags,
            published_at,
            fetched_at
        FROM discovery_exam_events
        WHERE review_status = 'approved'
          AND ($1::TEXT IS NULL OR content_type = $1)
          AND ($2::TEXT IS NULL OR province = $2)
          AND ($3::TEXT IS NULL OR city = $3)
          AND ($4::UUID IS NULL OR source_id = $4)
          AND ($5::TEXT IS NULL OR source_name ILIKE $5)
          AND ($6::TEXT IS NULL OR exam_level = $6 OR exam_level LIKE '%' || $6 || '%')
          AND ($7::TEXT IS NULL OR $7 = ANY(tags))
          AND ($8::TEXT IS NULL OR title ILIKE $8 OR summary ILIKE $8)
        ORDER BY
            (COALESCE(exam_time, registration_end, published_at, fetched_at) < now()) ASC,
            COALESCE(exam_time, registration_end, published_at, fetched_at) ASC,
            created_at DESC
        LIMIT $9 OFFSET $10
        "#,
    )
    .bind(&content_type)
    .bind(&province)
    .bind(&city)
    .bind(source_id)
    .bind(&source)
    .bind(&exam_level)
    .bind(&tag)
    .bind(&q)
    .bind(page_size)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;

    Ok(PageData {
        items,
        total,
        page,
        page_size,
    })
}

pub async fn list_feed_updates(
    state: &AppState,
    query: FeedUpdatesQuery,
) -> ApiResult<PageData<FeedItem>> {
    let page_size = normalize_page_size(query.page_size, 50)?;
    let content_type = normalize_optional(query.content_type);
    let province = normalize_optional(query.province);
    let city = normalize_optional(query.city);
    let source_id = query.source_id;
    let source = normalize_optional(query.source).map(|value| format!("%{value}%"));
    let exam_level = normalize_optional(query.exam_level);
    let tag = normalize_optional(query.tag);

    let items = query_feed_since(
        state,
        query.since,
        content_type,
        province,
        city,
        source_id,
        source,
        exam_level,
        tag,
        page_size,
    )
    .await?;
    let total = items.len() as i64;

    Ok(PageData {
        items,
        total,
        page: 1,
        page_size,
    })
}

pub async fn list_exams(state: &AppState, query: ExamQuery) -> ApiResult<PageData<FeedItem>> {
    let (page, page_size, offset) = normalize_page(query.page, query.page_size, 20)?;
    let province = normalize_optional(query.province);
    let city = normalize_optional(query.city);
    let source_id = query.source_id;
    let source = normalize_optional(query.source).map(|value| format!("%{value}%"));
    let exam_level = normalize_optional(query.exam_level);
    let tag = normalize_optional(query.tag);
    let status = normalize_optional(query.status);
    let q = normalize_optional(query.q).map(|value| format!("%{value}%"));

    let total: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM discovery_exam_events
        WHERE review_status = 'approved'
          AND content_type = 'exam_info'
          AND ($1::TEXT IS NULL OR province = $1)
          AND ($2::TEXT IS NULL OR city = $2)
          AND ($3::UUID IS NULL OR source_id = $3)
          AND ($4::TEXT IS NULL OR source_name ILIKE $4)
          AND ($5::TEXT IS NULL OR exam_level = $5 OR exam_level LIKE '%' || $5 || '%')
          AND ($6::TEXT IS NULL OR $6 = ANY(tags))
          AND ($7::TEXT IS NULL OR status = $7)
          AND ($8::TEXT IS NULL OR title ILIKE $8 OR summary ILIKE $8)
        "#,
    )
    .bind(&province)
    .bind(&city)
    .bind(source_id)
    .bind(&source)
    .bind(&exam_level)
    .bind(&tag)
    .bind(&status)
    .bind(&q)
    .fetch_one(&state.pool)
    .await?;

    let items = sqlx::query_as::<_, FeedItem>(
        r#"
        SELECT
            id,
            content_type,
            title,
            province,
            city,
            summary,
            source_id,
            source_name,
            source_url,
            exam_level,
            COALESCE(exam_time, registration_end, published_at, fetched_at) < now() AS is_expired,
            tags,
            published_at,
            fetched_at
        FROM discovery_exam_events
        WHERE review_status = 'approved'
          AND content_type = 'exam_info'
          AND ($1::TEXT IS NULL OR province = $1)
          AND ($2::TEXT IS NULL OR city = $2)
          AND ($3::UUID IS NULL OR source_id = $3)
          AND ($4::TEXT IS NULL OR source_name ILIKE $4)
          AND ($5::TEXT IS NULL OR exam_level = $5 OR exam_level LIKE '%' || $5 || '%')
          AND ($6::TEXT IS NULL OR $6 = ANY(tags))
          AND ($7::TEXT IS NULL OR status = $7)
          AND ($8::TEXT IS NULL OR title ILIKE $8 OR summary ILIKE $8)
        ORDER BY
            (COALESCE(exam_time, registration_end, published_at, fetched_at) < now()) ASC,
            COALESCE(exam_time, registration_end, published_at, fetched_at) ASC,
            created_at DESC
        LIMIT $9 OFFSET $10
        "#,
    )
    .bind(&province)
    .bind(&city)
    .bind(source_id)
    .bind(&source)
    .bind(&exam_level)
    .bind(&tag)
    .bind(&status)
    .bind(&q)
    .bind(page_size)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;

    Ok(PageData {
        items,
        total,
        page,
        page_size,
    })
}

pub async fn get_feed_detail(state: &AppState, id: Uuid) -> ApiResult<FeedDetail> {
    let mut detail = sqlx::query_as::<_, FeedDetail>(
        r#"
        SELECT
            id,
            content_type,
            title,
            province,
            city,
            exam_level,
            status,
            registration_start,
            registration_end,
            exam_time,
            venue,
            signup_url,
            COALESCE(exam_time, registration_end, published_at, fetched_at) < now() AS is_expired,
            source_name,
            source_url,
            summary,
            tags,
            confidence,
            published_at,
            fetched_at,
            $2 AS disclaimer
        FROM discovery_exam_events
        WHERE id = $1 AND review_status = 'approved'
        "#,
    )
    .bind(id)
    .bind(DISCOVERY_DISCLAIMER)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::NotFound("资讯不存在或未发布".to_string()))?;

    detail.disclaimer = DISCOVERY_DISCLAIMER.to_string();
    Ok(detail)
}

pub async fn get_exam_detail(state: &AppState, id: Uuid) -> ApiResult<FeedDetail> {
    let detail = get_feed_detail(state, id).await?;
    if detail.content_type != "exam_info" {
        return Err(ApiError::NotFound("考试信息不存在或未发布".to_string()));
    }
    Ok(detail)
}

pub async fn list_sources(state: &AppState) -> ApiResult<Vec<ExamSourceItem>> {
    let items = sqlx::query_as::<_, ExamSourceItem>(
        r#"
        SELECT
            id,
            name,
            url,
            source_type,
            content_type,
            province,
            city,
            organization,
            enabled,
            parser_key,
            last_synced_at,
            last_error
        FROM discovery_exam_sources
        ORDER BY created_at ASC
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(items)
}

pub async fn list_admin_events(
    state: &AppState,
    query: AdminEventQuery,
) -> ApiResult<PageData<AdminEventItem>> {
    let (page, page_size, offset) = normalize_page(query.page, query.page_size, 20)?;
    let review_status =
        normalize_optional(query.review_status).unwrap_or_else(|| "pending".to_string());
    let content_type = normalize_optional(query.content_type);
    let province = normalize_optional(query.province);
    let source_id = query.source_id;
    let source = normalize_optional(query.source).map(|value| format!("%{value}%"));
    let exam_level = normalize_optional(query.exam_level);
    let tag = normalize_optional(query.tag);
    let q = normalize_optional(query.q).map(|value| format!("%{value}%"));

    let total: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM discovery_exam_events
        WHERE review_status = $1
          AND ($2::TEXT IS NULL OR content_type = $2)
          AND ($3::TEXT IS NULL OR province = $3)
          AND ($4::UUID IS NULL OR source_id = $4)
          AND ($5::TEXT IS NULL OR source_name ILIKE $5)
          AND ($6::TEXT IS NULL OR exam_level = $6 OR exam_level LIKE '%' || $6 || '%')
          AND ($7::TEXT IS NULL OR $7 = ANY(tags))
          AND ($8::TEXT IS NULL OR title ILIKE $8 OR summary ILIKE $8)
        "#,
    )
    .bind(&review_status)
    .bind(&content_type)
    .bind(&province)
    .bind(source_id)
    .bind(&source)
    .bind(&exam_level)
    .bind(&tag)
    .bind(&q)
    .fetch_one(&state.pool)
    .await?;

    let items = sqlx::query_as::<_, AdminEventItem>(
        r#"
        SELECT
            id,
            content_type,
            title,
            province,
            city,
            summary,
            source_id,
            source_name,
            source_url,
            exam_level,
            COALESCE(exam_time, registration_end, published_at, fetched_at) < now() AS is_expired,
            review_status,
            confidence,
            tags,
            published_at,
            fetched_at,
            updated_at
        FROM discovery_exam_events
        WHERE review_status = $1
          AND ($2::TEXT IS NULL OR content_type = $2)
          AND ($3::TEXT IS NULL OR province = $3)
          AND ($4::UUID IS NULL OR source_id = $4)
          AND ($5::TEXT IS NULL OR source_name ILIKE $5)
          AND ($6::TEXT IS NULL OR exam_level = $6 OR exam_level LIKE '%' || $6 || '%')
          AND ($7::TEXT IS NULL OR $7 = ANY(tags))
          AND ($8::TEXT IS NULL OR title ILIKE $8 OR summary ILIKE $8)
        ORDER BY updated_at DESC
        LIMIT $9 OFFSET $10
        "#,
    )
    .bind(&review_status)
    .bind(&content_type)
    .bind(&province)
    .bind(source_id)
    .bind(&source)
    .bind(&exam_level)
    .bind(&tag)
    .bind(&q)
    .bind(page_size)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;

    Ok(PageData {
        items,
        total,
        page,
        page_size,
    })
}

pub async fn review_event(
    state: &AppState,
    id: Uuid,
    request: ReviewEventRequest,
) -> ApiResult<AdminEventItem> {
    if !matches!(
        request.review_status.as_str(),
        "pending" | "approved" | "rejected"
    ) {
        return Err(ApiError::BadRequest("review_status 不合法".to_string()));
    }

    let item = sqlx::query_as::<_, AdminEventItem>(
        r#"
        UPDATE discovery_exam_events
        SET review_status = $2, updated_at = now()
        WHERE id = $1
        RETURNING
            id,
            content_type,
            title,
            province,
            city,
            summary,
            source_id,
            source_name,
            source_url,
            exam_level,
            COALESCE(exam_time, registration_end, published_at, fetched_at) < now() AS is_expired,
            review_status,
            confidence,
            tags,
            published_at,
            fetched_at,
            updated_at
        "#,
    )
    .bind(id)
    .bind(&request.review_status)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::NotFound("资讯不存在".to_string()))?;

    Ok(item)
}

pub async fn delete_event(state: &AppState, id: Uuid) -> ApiResult<()> {
    let mut transaction = state.pool.begin().await?;
    let source_id: Option<Uuid> = sqlx::query_scalar(
        r#"
        DELETE FROM discovery_exam_events
        WHERE id = $1
        RETURNING source_id
        "#,
    )
    .bind(id)
    .fetch_optional(&mut *transaction)
    .await?;

    let Some(source_id) = source_id else {
        return Err(ApiError::NotFound("资讯不存在".to_string()));
    };

    sqlx::query(
        r#"
        DELETE FROM discovery_raw_articles
        WHERE source_id = $1
        "#,
    )
    .bind(source_id)
    .execute(&mut *transaction)
    .await?;

    transaction.commit().await?;
    Ok(())
}

pub async fn get_llm_settings(state: &AppState) -> ApiResult<LlmSettingsResponse> {
    let value = load_llm_settings_value(state).await?;
    Ok(LlmSettingsResponse {
        api_base_url: value
            .get("api_base_url")
            .and_then(Value::as_str)
            .unwrap_or(&state.config.llm_api_base_url)
            .to_string(),
        model: value
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or(&state.config.llm_model)
            .to_string(),
        api_key_configured: value
            .get("api_key")
            .and_then(Value::as_str)
            .map(|value| !value.is_empty())
            .unwrap_or_else(|| state.config.llm_api_key.is_some()),
    })
}

pub async fn update_llm_settings(
    state: &AppState,
    request: UpdateLlmSettingsRequest,
) -> ApiResult<LlmSettingsResponse> {
    let current = load_llm_settings_value(state).await?;
    let api_key = request
        .api_key
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            current
                .get("api_key")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .unwrap_or_default();
    let api_base_url = request
        .api_base_url
        .trim()
        .trim_end_matches('/')
        .to_string();
    let model = request.model.trim().to_string();
    if api_base_url.is_empty() {
        return Err(ApiError::BadRequest(
            "LLM API Base URL 不能为空".to_string(),
        ));
    }
    if model.is_empty() {
        return Err(ApiError::BadRequest("LLM 模型不能为空".to_string()));
    }

    let value = serde_json::json!({
        "api_base_url": api_base_url,
        "api_key": api_key,
        "model": model
    });
    sqlx::query(
        r#"
        INSERT INTO system_settings (key, value)
        VALUES ('llm', $1)
        ON CONFLICT (key) DO UPDATE
        SET value = EXCLUDED.value, updated_at = now()
        "#,
    )
    .bind(value)
    .execute(&state.pool)
    .await?;

    get_llm_settings(state).await
}

pub async fn test_llm_settings(
    state: &AppState,
    request: TestLlmRequest,
) -> ApiResult<TestLlmResponse> {
    let value = load_llm_settings_value(state).await?;
    let api_base_url = request
        .api_base_url
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            value
                .get("api_base_url")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .unwrap_or_else(|| state.config.llm_api_base_url.clone());
    let model = request
        .model
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            value
                .get("model")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
        .unwrap_or_else(|| state.config.llm_model.clone());
    let api_key = request
        .api_key
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            value
                .get("api_key")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
        })
        .or_else(|| state.config.llm_api_key.clone());

    let client = LlmClient::new(
        reqwest::Client::builder()
            .timeout(state.config.crawler_timeout)
            .build()
            .map_err(|err| ApiError::Crawl(err.to_string()))?,
        api_base_url,
        api_key,
        model,
    );
    let extraction = match client
        .extract_article(&LlmArticleInput {
            title: "重庆市业余无线电台操作技术能力验证考试通知".to_string(),
            province: Some("重庆市".to_string()),
            source_name: "LLM 测试".to_string(),
            source_url: "https://example.invalid/test".to_string(),
            published_at: None,
            content_text: "报名时间为2026-06-10至2026-06-20，考试类别为A类，考试地点为重庆市。"
                .to_string(),
        })
        .await
    {
        Ok(extraction) => extraction,
        Err(err) => {
            return Ok(TestLlmResponse {
                success: false,
                message: format!("LLM 测试失败：{err}"),
                content_type: None,
                summary: None,
            });
        }
    };

    let Some(extraction) = extraction else {
        return Ok(TestLlmResponse {
            success: false,
            message: "LLM API Key 未配置".to_string(),
            content_type: None,
            summary: None,
        });
    };

    Ok(TestLlmResponse {
        success: true,
        message: "LLM 测试成功".to_string(),
        content_type: Some(extraction.content_type),
        summary: extraction.summary,
    })
}

async fn load_llm_settings_value(state: &AppState) -> ApiResult<Value> {
    let value: Option<Value> =
        sqlx::query_scalar("SELECT value FROM system_settings WHERE key = 'llm'")
            .fetch_optional(&state.pool)
            .await?;
    Ok(value.unwrap_or_else(|| {
        serde_json::json!({
            "api_base_url": state.config.llm_api_base_url,
            "api_key": state.config.llm_api_key.clone().unwrap_or_default(),
            "model": state.config.llm_model
        })
    }))
}

struct SourceConfig {
    id: Uuid,
    name: String,
    url: String,
    source_type: String,
    enabled: bool,
    parser_key: String,
    parser_config: Value,
}

pub async fn sync_source(state: &AppState, source_id: Uuid) -> ApiResult<SyncResult> {
    let source = sqlx::query_as!(
        SourceConfig,
        r#"
        SELECT id, name, url, source_type, enabled, parser_key, parser_config
        FROM discovery_exam_sources
        WHERE id = $1
        "#,
        source_id
    )
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::NotFound("来源不存在".to_string()))?;

    if !source.enabled {
        return Err(ApiError::BadRequest("来源已禁用".to_string()));
    }

    if !matches!(source.source_type.as_str(), "api" | "html") {
        return Err(ApiError::BadRequest(format!(
            "暂不支持同步 {} 来源：{}",
            source.source_type, source.name
        )));
    }

    tracing::info!(
        source_id = %source.id,
        source_name = %source.name,
        source_type = %source.source_type,
        parser_key = %source.parser_key,
        url = %source.url,
        "discovery source sync started"
    );

    let log_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO discovery_exam_sync_logs (source_id, success)
        VALUES ($1, FALSE)
        RETURNING id
        "#,
    )
    .bind(source.id)
    .fetch_one(&state.pool)
    .await?;

    let mut client_builder = reqwest::Client::builder()
        .timeout(state.config.crawler_timeout)
        .redirect(reqwest::redirect::Policy::limited(5));
    if source
        .parser_config
        .get("no_proxy")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        client_builder = client_builder.no_proxy();
    }
    let client = client_builder
        .build()
        .map_err(|err| ApiError::Crawl(err.to_string()))?;

    let fetched = crawler::fetch_source(
        &client,
        &source.url,
        &source.parser_config,
        state.config.crawler_max_bytes,
    )
    .await;

    match fetched {
        Ok(document) => {
            let fetched_at = Utc::now();
            let content_hash = sha256_hex(&document.body);
            let title = format!("{} {}", source.name, fetched_at.format("%Y-%m-%d %H:%M:%S"));
            let raw_url = format!("{}#fetched_at={}", document.url, fetched_at.timestamp());
            let raw_inserted = sqlx::query(
                r#"
                INSERT INTO discovery_raw_articles (
                    source_id,
                    title,
                    url,
                    raw_content,
                    clean_text,
                    content_hash,
                    extraction_status
                )
                VALUES ($1, $2, $3, $4, $4, $5, 'pending')
                ON CONFLICT (content_hash) DO NOTHING
                "#,
            )
            .bind(source.id)
            .bind(&title)
            .bind(&raw_url)
            .bind(&document.body)
            .bind(&content_hash)
            .execute(&state.pool)
            .await?
            .rows_affected() as i64;

            let parsed_result = parse_and_store_events(state, &source, &document.body).await?;
            let ignored = if raw_inserted == 0
                && parsed_result.inserted_count == 0
                && parsed_result.updated_count == 0
            {
                1
            } else {
                0
            };
            sqlx::query(
                r#"
                UPDATE discovery_exam_sources
                SET last_synced_at = now(), last_error = NULL, updated_at = now()
                WHERE id = $1
                "#,
            )
            .bind(source.id)
            .execute(&state.pool)
            .await?;

            sqlx::query(
                r#"
                UPDATE discovery_exam_sync_logs
                SET
                    finished_at = now(),
                    success = TRUE,
                    fetched_count = 1,
                    inserted_count = $2,
                    updated_count = $3
                WHERE id = $1
                "#,
            )
            .bind(log_id)
            .bind(parsed_result.inserted_count)
            .bind(parsed_result.updated_count)
            .execute(&state.pool)
            .await?;

            tracing::info!(
                source_id = %source.id,
                source_name = %source.name,
                raw_inserted,
                parsed_inserted = parsed_result.inserted_count,
                parsed_updated = parsed_result.updated_count,
                ignored,
                "discovery source sync completed"
            );

            Ok(SyncResult {
                source_id,
                fetched_count: 1,
                inserted_count: parsed_result.inserted_count,
                updated_count: parsed_result.updated_count,
                ignored_count: ignored,
            })
        }
        Err(err) => {
            let message = err.to_string();
            tracing::warn!(
                source_id = %source.id,
                source_name = %source.name,
                source_type = %source.source_type,
                parser_key = %source.parser_key,
                url = %source.url,
                error = %message,
                "discovery source sync failed"
            );
            sqlx::query(
                r#"
                UPDATE discovery_exam_sources
                SET last_error = $2, updated_at = now()
                WHERE id = $1
                "#,
            )
            .bind(source.id)
            .bind(&message)
            .execute(&state.pool)
            .await?;

            sqlx::query(
                r#"
                UPDATE discovery_exam_sync_logs
                SET finished_at = now(), success = FALSE, error_message = $2
                WHERE id = $1
                "#,
            )
            .bind(log_id)
            .bind(&message)
            .execute(&state.pool)
            .await?;

            Err(err)
        }
    }
}

struct ParseStoreResult {
    inserted_count: i64,
    updated_count: i64,
}

async fn parse_and_store_events(
    state: &AppState,
    source: &SourceConfig,
    body: &str,
) -> ApiResult<ParseStoreResult> {
    let events = match source.parser_key.as_str() {
        "sichuan_exam_api" => {
            parser::parse_sichuan_exam_api(body, &source.url).map_err(ApiError::Internal)?
        }
        "crac_zhipu_exam_list_api" => parser::parse_crac_zhipu_exam_list(
            body,
            source
                .parser_config
                .get("detail_url_template")
                .and_then(Value::as_str),
        )
        .map_err(ApiError::Internal)?,
        "crac_zhipu_exam_advice_api" => parser::parse_crac_zhipu_advice(
            body,
            source
                .parser_config
                .get("detail_url_template")
                .and_then(Value::as_str),
        )
        .map_err(ApiError::Internal)?,
        "chongqing_notice_table_data_llm" => {
            parse_chongqing_notice_table_data(state, source, body).await?
        }
        _ => Vec::new(),
    };

    let mut inserted_count = 0;
    let mut updated_count = 0;
    for event in events {
        let existed: bool = sqlx::query_scalar(
            r#"
            SELECT EXISTS (
                SELECT 1
                FROM discovery_exam_events
                WHERE external_source = $1 AND external_id = $2
            )
            "#,
        )
        .bind(&event.external_source)
        .bind(&event.external_id)
        .fetch_one(&state.pool)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO discovery_exam_events (
                source_id,
                external_source,
                external_id,
                dedup_key,
                title,
                province,
                city,
                exam_level,
                status,
                registration_start,
                registration_end,
                exam_time,
                venue,
                signup_url,
                review_status,
                source_name,
                source_url,
                summary,
                confidence,
                published_at,
                content_type,
                tags,
                llm_model,
                llm_raw_output
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, 'pending', $15, $16, $17, $18, $19, $20, $21, $22, $23)
            ON CONFLICT (dedup_key)
            WHERE dedup_key IS NOT NULL
            DO UPDATE
            SET
                external_source = EXCLUDED.external_source,
                external_id = EXCLUDED.external_id,
                title = EXCLUDED.title,
                province = EXCLUDED.province,
                city = EXCLUDED.city,
                exam_level = EXCLUDED.exam_level,
                status = EXCLUDED.status,
                registration_start = EXCLUDED.registration_start,
                registration_end = EXCLUDED.registration_end,
                exam_time = EXCLUDED.exam_time,
                venue = EXCLUDED.venue,
                signup_url = EXCLUDED.signup_url,
                summary = EXCLUDED.summary,
                confidence = EXCLUDED.confidence,
                published_at = EXCLUDED.published_at,
                content_type = EXCLUDED.content_type,
                tags = EXCLUDED.tags,
                llm_model = EXCLUDED.llm_model,
                llm_raw_output = EXCLUDED.llm_raw_output,
                updated_at = now()
            "#,
        )
        .bind(source.id)
        .bind(&event.external_source)
        .bind(&event.external_id)
        .bind(&event.dedup_key)
        .bind(&event.title)
        .bind(&event.province)
        .bind(&event.city)
        .bind(&event.exam_level)
        .bind(&event.status)
        .bind(event.registration_start)
        .bind(event.registration_end)
        .bind(event.exam_time)
        .bind(&event.venue)
        .bind(&event.signup_url)
        .bind(&source.name)
        .bind(&event.source_url)
        .bind(&event.summary)
        .bind(event.confidence)
        .bind(event.published_at)
        .bind(&event.content_type)
        .bind(&event.tags)
        .bind(&event.llm_model)
        .bind(&event.llm_raw_output)
        .execute(&state.pool)
        .await?;

        if existed {
            updated_count += 1;
        } else {
            inserted_count += 1;
        }
    }

    Ok(ParseStoreResult {
        inserted_count,
        updated_count,
    })
}

async fn parse_chongqing_notice_table_data(
    state: &AppState,
    source: &SourceConfig,
    body: &str,
) -> ApiResult<Vec<parser::ParsedEvent>> {
    let articles = parser::extract_chongqing_articles(body).map_err(ApiError::Internal)?;
    let llm_max_items = source
        .parser_config
        .get("llm_max_items")
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or(10);
    let settings = load_llm_settings_value(state).await?;
    let llm = LlmClient::new(
        reqwest::Client::builder()
            .timeout(state.config.crawler_timeout)
            .build()
            .map_err(|err| ApiError::Crawl(err.to_string()))?,
        settings
            .get("api_base_url")
            .and_then(Value::as_str)
            .unwrap_or(&state.config.llm_api_base_url)
            .to_string(),
        settings
            .get("api_key")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
            .or_else(|| state.config.llm_api_key.clone()),
        settings
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or(&state.config.llm_model)
            .to_string(),
    );
    let mut events = Vec::new();

    for (index, article) in articles.into_iter().enumerate() {
        let existing_extraction = find_reusable_chongqing_extraction(
            state,
            &article.id,
            &article.title,
            &article.content_hash,
        )
        .await?;
        let extraction = if let Some(extraction) = existing_extraction {
            tracing::info!(
                article_id = %article.id,
                title = %article.title,
                "chongqing article reused previous llm extraction"
            );
            Some(extraction)
        } else if index < llm_max_items {
            let extraction = llm
                .extract_article(&LlmArticleInput {
                    title: article.title.clone(),
                    province: Some("重庆市".to_string()),
                    source_name: source.name.clone(),
                    source_url: parser::build_absolute_url(&source.url, &article.href),
                    published_at: article.release_date.clone(),
                    content_text: article.content_text.clone(),
                })
                .await?;
            if extraction.is_some() {
                tracing::info!(
                    article_id = %article.id,
                    title = %article.title,
                    "chongqing article extracted by llm"
                );
            }
            extraction
        } else {
            tracing::info!(
                article_id = %article.id,
                title = %article.title,
                llm_max_items,
                "chongqing article used fallback extraction after llm limit"
            );
            None
        };
        events.push(parser::build_chongqing_event(
            &article,
            &source.url,
            extraction,
        ));
    }

    Ok(events)
}

async fn find_reusable_chongqing_extraction(
    state: &AppState,
    external_id: &str,
    title: &str,
    content_hash: &str,
) -> ApiResult<Option<LlmArticleExtraction>> {
    let row = sqlx::query!(
        r#"
        SELECT title, llm_model, llm_raw_output
        FROM discovery_exam_events
        WHERE external_source = 'chongqing_notice_table_data'
          AND external_id = $1
        LIMIT 1
        "#,
        external_id
    )
    .fetch_optional(&state.pool)
    .await?;

    let Some(row) = row else {
        return Ok(None);
    };
    let Some(llm_raw_output) = row.llm_raw_output else {
        return Ok(None);
    };
    let Some(standard_json) = llm_raw_output.get("standard").cloned() else {
        return Ok(None);
    };
    let old_hash = standard_json
        .get("source")
        .and_then(|source| source.get("content_hash"))
        .and_then(Value::as_str);

    let is_same_content = old_hash == Some(content_hash);
    let is_legacy_same_title = old_hash.is_none() && row.title == title;
    if is_same_content || is_legacy_same_title {
        return Ok(Some(parser::extraction_from_standard_json(
            standard_json,
            row.llm_model,
        )));
    }

    Ok(None)
}

fn sha256_hex(value: &str) -> String {
    let digest = Sha256::digest(value.as_bytes());
    format!("{digest:x}")
}

async fn query_feed_since(
    state: &AppState,
    since: DateTime<Utc>,
    content_type: Option<String>,
    province: Option<String>,
    city: Option<String>,
    source_id: Option<Uuid>,
    source: Option<String>,
    exam_level: Option<String>,
    tag: Option<String>,
    page_size: i64,
) -> ApiResult<Vec<FeedItem>> {
    let items = sqlx::query_as::<_, FeedItem>(
        r#"
        SELECT
            id,
            content_type,
            title,
            province,
            city,
            summary,
            source_id,
            source_name,
            source_url,
            exam_level,
            COALESCE(exam_time, registration_end, published_at, fetched_at) < now() AS is_expired,
            tags,
            published_at,
            fetched_at
        FROM discovery_exam_events
        WHERE review_status = 'approved'
          AND updated_at > $1
          AND ($2::TEXT IS NULL OR content_type = $2)
          AND ($3::TEXT IS NULL OR province = $3)
          AND ($4::TEXT IS NULL OR city = $4)
          AND ($5::UUID IS NULL OR source_id = $5)
          AND ($6::TEXT IS NULL OR source_name ILIKE $6)
          AND ($7::TEXT IS NULL OR exam_level = $7 OR exam_level LIKE '%' || $7 || '%')
          AND ($8::TEXT IS NULL OR $8 = ANY(tags))
        ORDER BY updated_at DESC
        LIMIT $9
        "#,
    )
    .bind(since)
    .bind(&content_type)
    .bind(&province)
    .bind(&city)
    .bind(source_id)
    .bind(&source)
    .bind(&exam_level)
    .bind(&tag)
    .bind(page_size)
    .fetch_all(&state.pool)
    .await?;

    Ok(items)
}

fn normalize_page(
    page: Option<i64>,
    page_size: Option<i64>,
    default_size: i64,
) -> ApiResult<(i64, i64, i64)> {
    let page = page.unwrap_or(1);
    if page < 1 {
        return Err(ApiError::BadRequest("page 必须大于等于 1".to_string()));
    }

    let page_size = normalize_page_size(page_size, default_size)?;
    let offset = (page - 1) * page_size;
    Ok((page, page_size, offset))
}

fn normalize_page_size(page_size: Option<i64>, default_size: i64) -> ApiResult<i64> {
    let page_size = page_size.unwrap_or(default_size);
    if !(1..=100).contains(&page_size) {
        return Err(ApiError::BadRequest(
            "page_size 必须在 1 到 100 之间".to_string(),
        ));
    }
    Ok(page_size)
}

fn normalize_optional(value: Option<String>) -> Option<String> {
    value.and_then(|value| {
        let value = value.trim().to_string();
        if value.is_empty() {
            None
        } else {
            Some(value)
        }
    })
}
