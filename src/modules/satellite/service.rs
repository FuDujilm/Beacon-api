use crate::{
    app::AppState,
    error::{ApiError, ApiResult},
    response::PageData,
};
use anyhow::Context;
use reqwest::Client;
use serde_json::json;
use tokio::time::{interval, MissedTickBehavior};
use uuid::Uuid;

use super::models::{
    AmsatCatalogRow, AmsatEnvelope, AmsatSummaryRow, FrequencySourceRow, SatelliteDetail,
    SatelliteItem, SatelliteQuery, SatelliteStatusSummaryItem, SatelliteSyncResult,
    SatelliteSyncStatus, SatelliteTransponderItem, SatelliteUpdatesQuery, SatnogsSourceRow,
};

const SYNC_SOURCE: &str = "satellite_catalog";

pub async fn list_satellites(
    state: &AppState,
    query: SatelliteQuery,
) -> ApiResult<PageData<SatelliteItem>> {
    let (page, page_size, offset) = normalize_page(query.page, query.page_size, 50)?;
    let q = normalize_optional(query.q);
    let q_like = q.as_ref().map(|value| format!("%{value}%"));
    let norad = q.as_deref().and_then(|value| value.parse::<i32>().ok());
    let status = normalize_optional(query.status);

    let total: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM satellites
        WHERE ($1::TEXT IS NULL OR status = $1)
          AND ($2::TIMESTAMPTZ IS NULL OR updated_at > $2)
          AND (
            $3::TEXT IS NULL
            OR name ILIKE $3
            OR display_name ILIKE $3
            OR callsign ILIKE $3
            OR $4::INTEGER IS NOT NULL AND norad_cat_id = $4
            OR EXISTS (SELECT 1 FROM unnest(aliases) alias WHERE alias ILIKE $3)
          )
        "#,
    )
    .bind(&status)
    .bind(query.updated_since)
    .bind(&q_like)
    .bind(norad)
    .fetch_one(&state.pool)
    .await?;

    let items = sqlx::query_as::<_, SatelliteItem>(
        r#"
        SELECT
            id, name, display_name, norad_cat_id, satnogs_id, callsign, aliases,
            status, countries, operator, website, image_url, amsat_name,
            amsat_display_name, amsat_report_count, amsat_latest_reported_at,
            source_updated_at, updated_at
        FROM satellites
        WHERE ($1::TEXT IS NULL OR status = $1)
          AND ($2::TIMESTAMPTZ IS NULL OR updated_at > $2)
          AND (
            $3::TEXT IS NULL
            OR name ILIKE $3
            OR display_name ILIKE $3
            OR callsign ILIKE $3
            OR $4::INTEGER IS NOT NULL AND norad_cat_id = $4
            OR EXISTS (SELECT 1 FROM unnest(aliases) alias WHERE alias ILIKE $3)
          )
        ORDER BY
            CASE WHEN status = 'alive' THEN 0 ELSE 1 END,
            display_name ASC
        LIMIT $5 OFFSET $6
        "#,
    )
    .bind(&status)
    .bind(query.updated_since)
    .bind(&q_like)
    .bind(norad)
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

pub async fn list_satellite_updates(
    state: &AppState,
    query: SatelliteUpdatesQuery,
) -> ApiResult<PageData<SatelliteItem>> {
    list_satellites(
        state,
        SatelliteQuery {
            q: None,
            status: None,
            updated_since: Some(query.since),
            page: Some(1),
            page_size: query.page_size,
        },
    )
    .await
}

pub async fn get_satellite_detail(state: &AppState, id: Uuid) -> ApiResult<SatelliteDetail> {
    let satellite = sqlx::query_as::<_, SatelliteItem>(
        r#"
        SELECT
            id, name, display_name, norad_cat_id, satnogs_id, callsign, aliases,
            status, countries, operator, website, image_url, amsat_name,
            amsat_display_name, amsat_report_count, amsat_latest_reported_at,
            source_updated_at, updated_at
        FROM satellites
        WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::NotFound("卫星不存在".to_string()))?;

    let transponders = list_transponders(state, id).await?;
    let status_summaries = list_status_summaries(state, id).await?;

    Ok(SatelliteDetail {
        satellite,
        transponders,
        status_summaries,
    })
}

pub async fn list_transponders(
    state: &AppState,
    satellite_id: Uuid,
) -> ApiResult<Vec<SatelliteTransponderItem>> {
    Ok(sqlx::query_as::<_, SatelliteTransponderItem>(
        r#"
        SELECT id, satellite_id, uplink, downlink, beacon, mode, callsign, source, is_active, updated_at
        FROM satellite_transponders
        WHERE satellite_id = $1
        ORDER BY source ASC, downlink ASC NULLS LAST
        "#,
    )
    .bind(satellite_id)
    .fetch_all(&state.pool)
    .await?)
}

pub async fn list_status_summaries(
    state: &AppState,
    satellite_id: Uuid,
) -> ApiResult<Vec<SatelliteStatusSummaryItem>> {
    Ok(sqlx::query_as::<_, SatelliteStatusSummaryItem>(
        r#"
        SELECT
            id,
            satellite_id,
            amsat_name,
            satellite_display_name,
            report,
            CASE report
                WHEN 'Heard' THEN 'Satellite active'
                WHEN 'Telemetry Only' THEN 'Telemetry or beacon only'
                WHEN 'Not Heard' THEN 'No signal'
                WHEN 'Crew Active' THEN 'ISS crew voice active'
                ELSE report
            END AS report_label,
            CASE report
                WHEN 'Heard' THEN 'active'
                WHEN 'Crew Active' THEN 'crew_active'
                WHEN 'Telemetry Only' THEN 'telemetry'
                WHEN 'Not Heard' THEN 'silent'
                ELSE 'unknown'
            END AS status_level,
            report IN ('Heard', 'Crew Active', 'Telemetry Only') AS is_positive,
            report_count,
            latest_reported_at,
            updated_at
        FROM satellite_status_summaries
        WHERE satellite_id = $1
        ORDER BY
            CASE report
                WHEN 'Crew Active' THEN 0
                WHEN 'Heard' THEN 1
                WHEN 'Telemetry Only' THEN 2
                WHEN 'Not Heard' THEN 3
                ELSE 4
            END,
            latest_reported_at DESC NULLS LAST,
            report ASC
        "#,
    )
    .bind(satellite_id)
    .fetch_all(&state.pool)
    .await?)
}

pub async fn latest_sync_status(state: &AppState) -> ApiResult<Option<SatelliteSyncStatus>> {
    Ok(sqlx::query_as::<_, SatelliteSyncStatus>(
        r#"
        SELECT id, source, status, fetched_count, inserted_count, updated_count, ignored_count,
               error, started_at, finished_at
        FROM satellite_sync_runs
        WHERE source = $1
        ORDER BY started_at DESC
        LIMIT 1
        "#,
    )
    .bind(SYNC_SOURCE)
    .fetch_optional(&state.pool)
    .await?)
}

pub fn spawn_sync_loop(state: AppState) {
    if !state.config.satellite_sync_enabled {
        tracing::info!("satellite sync disabled");
        return;
    }

    tokio::spawn(async move {
        if let Err(error) = sync_satellites(&state).await {
            tracing::warn!(error = ?error, "initial satellite sync failed");
        }

        let mut ticker = interval(state.config.satellite_sync_interval);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            ticker.tick().await;
            if let Err(error) = sync_satellites(&state).await {
                tracing::warn!(error = ?error, "scheduled satellite sync failed");
            }
        }
    });
}

pub async fn sync_satellites(state: &AppState) -> ApiResult<SatelliteSyncResult> {
    let running: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM satellite_sync_runs WHERE source = $1 AND status = 'running'",
    )
    .bind(SYNC_SOURCE)
    .fetch_one(&state.pool)
    .await?;
    if running > 0 {
        return Err(ApiError::Conflict("卫星同步正在运行".to_string()));
    }

    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO satellite_sync_runs (source, status) VALUES ($1, 'running') RETURNING id",
    )
    .bind(SYNC_SOURCE)
    .fetch_one(&state.pool)
    .await?;

    let result = sync_satellites_inner(state).await;
    match result {
        Ok(stats) => {
            sqlx::query(
                r#"
                UPDATE satellite_sync_runs
                SET status = 'success',
                    fetched_count = $2,
                    inserted_count = $3,
                    updated_count = $4,
                    ignored_count = $5,
                    finished_at = now()
                WHERE id = $1
                "#,
            )
            .bind(run_id)
            .bind(stats.fetched_count)
            .bind(stats.inserted_count)
            .bind(stats.updated_count)
            .bind(stats.ignored_count)
            .execute(&state.pool)
            .await?;
            Ok(SatelliteSyncResult { run_id, ..stats })
        }
        Err(error) => {
            let message = error.to_string();
            sqlx::query(
                "UPDATE satellite_sync_runs SET status = 'failed', error = $2, finished_at = now() WHERE id = $1",
            )
            .bind(run_id)
            .bind(message)
            .execute(&state.pool)
            .await?;
            Err(error)
        }
    }
}

async fn sync_satellites_inner(state: &AppState) -> ApiResult<SatelliteSyncResult> {
    let client = Client::builder()
        .timeout(state.config.crawler_timeout)
        .build()
        .map_err(|error| ApiError::Internal(error.into()))?;

    let active = fetch_json::<Vec<FrequencySourceRow>>(
        &client,
        &state.config.satellite_active_frequencies_url,
    )
    .await?;
    let all =
        fetch_json::<Vec<FrequencySourceRow>>(&client, &state.config.satellite_all_frequencies_url)
            .await?;
    let satnogs =
        fetch_json::<Vec<SatnogsSourceRow>>(&client, &state.config.satellite_satnogs_url).await?;
    let amsat_catalog = fetch_json::<AmsatEnvelope<AmsatCatalogRow>>(
        &client,
        &state.config.satellite_amsat_catalog_url,
    )
    .await?;
    let amsat_summary = fetch_json::<AmsatEnvelope<AmsatSummaryRow>>(
        &client,
        &state.config.satellite_amsat_summary_url,
    )
    .await?;

    let fetched_count = active.len()
        + all.len()
        + satnogs.len()
        + amsat_catalog.data.len()
        + amsat_summary.data.len();
    let mut inserted_count = 0;
    let mut updated_count = 0;
    let mut ignored_count = 0;

    for row in &satnogs {
        match upsert_satnogs_satellite(state, row).await? {
            UpsertOutcome::Inserted => inserted_count += 1,
            UpsertOutcome::Updated => updated_count += 1,
            UpsertOutcome::Ignored => ignored_count += 1,
        }
    }

    for row in all.iter().chain(active.iter()) {
        match upsert_frequency_row(state, row).await? {
            UpsertOutcome::Inserted => inserted_count += 1,
            UpsertOutcome::Updated => updated_count += 1,
            UpsertOutcome::Ignored => ignored_count += 1,
        }
    }

    for row in &amsat_catalog.data {
        match upsert_amsat_catalog_row(state, row).await? {
            UpsertOutcome::Inserted => inserted_count += 1,
            UpsertOutcome::Updated => updated_count += 1,
            UpsertOutcome::Ignored => ignored_count += 1,
        }
    }

    for row in &amsat_summary.data {
        match upsert_amsat_summary_row(state, row).await? {
            UpsertOutcome::Inserted => inserted_count += 1,
            UpsertOutcome::Updated => updated_count += 1,
            UpsertOutcome::Ignored => ignored_count += 1,
        }
    }

    Ok(SatelliteSyncResult {
        run_id: Uuid::nil(),
        fetched_count: fetched_count as i32,
        inserted_count,
        updated_count,
        ignored_count,
    })
}

async fn fetch_json<T>(client: &Client, url: &str) -> ApiResult<T>
where
    T: serde::de::DeserializeOwned,
{
    client
        .get(url)
        .send()
        .await
        .with_context(|| format!("请求失败：{url}"))
        .map_err(ApiError::Internal)?
        .error_for_status()
        .with_context(|| format!("响应状态异常：{url}"))
        .map_err(ApiError::Internal)?
        .json::<T>()
        .await
        .with_context(|| format!("JSON 解析失败：{url}"))
        .map_err(ApiError::Internal)
}

#[derive(Clone, Copy)]
enum UpsertOutcome {
    Inserted,
    Updated,
    Ignored,
}

async fn upsert_satnogs_satellite(
    state: &AppState,
    row: &SatnogsSourceRow,
) -> ApiResult<UpsertOutcome> {
    let normalized_name = normalize_name(&row.name);
    if normalized_name.is_empty() {
        return Ok(UpsertOutcome::Ignored);
    }
    let norad = row.norad_cat_id.and_then(|value| {
        if value.is_finite() && value > 0.0 {
            Some(value as i32)
        } else {
            None
        }
    });
    let aliases = split_aliases(row.names.as_deref());
    let raw = serde_json::to_value(row).unwrap_or_else(|_| json!({}));
    let existing_id = find_satellite_id(state, norad, &normalized_name, &aliases).await?;

    if let Some(id) = existing_id {
        sqlx::query(
            r#"
            UPDATE satellites
            SET name = $2,
                display_name = $3,
                norad_cat_id = COALESCE($4, norad_cat_id),
                satnogs_id = COALESCE($5, satnogs_id),
                aliases = ARRAY(SELECT DISTINCT unnest(aliases || $6::TEXT[])),
                status = COALESCE($7, status),
                countries = COALESCE(NULLIF($8, ''), countries),
                operator = COALESCE(NULLIF($9, ''), operator),
                website = COALESCE(NULLIF($10, ''), website),
                image_url = COALESCE(NULLIF($11, ''), image_url),
                launched_at = COALESCE($12, launched_at),
                decayed_at = COALESCE($13, decayed_at),
                source_updated_at = COALESCE($14, source_updated_at),
                raw_json = raw_json || jsonb_build_object('satnogs', $15::jsonb),
                updated_at = now()
            WHERE id = $1
            "#,
        )
        .bind(id)
        .bind(&row.name)
        .bind(&row.name)
        .bind(norad)
        .bind(&row.sat_id)
        .bind(&aliases)
        .bind(&row.status)
        .bind(&row.countries)
        .bind(&row.operator)
        .bind(&row.website)
        .bind(resolve_satnogs_image_url(row.image.as_deref()))
        .bind(row.launched)
        .bind(row.decayed)
        .bind(row.updated)
        .bind(raw)
        .execute(&state.pool)
        .await?;
        Ok(UpsertOutcome::Updated)
    } else {
        sqlx::query(
            r#"
            INSERT INTO satellites (
                name, display_name, normalized_name, norad_cat_id, satnogs_id,
                aliases, status, countries, operator, website, image_url,
                launched_at, decayed_at, source_updated_at, raw_json
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, NULLIF($8, ''), NULLIF($9, ''),
                    NULLIF($10, ''), NULLIF($11, ''), $12, $13, $14,
                    jsonb_build_object('satnogs', $15::jsonb))
            "#,
        )
        .bind(&row.name)
        .bind(&row.name)
        .bind(&normalized_name)
        .bind(norad)
        .bind(&row.sat_id)
        .bind(&aliases)
        .bind(&row.status)
        .bind(&row.countries)
        .bind(&row.operator)
        .bind(&row.website)
        .bind(resolve_satnogs_image_url(row.image.as_deref()))
        .bind(row.launched)
        .bind(row.decayed)
        .bind(row.updated)
        .bind(raw)
        .execute(&state.pool)
        .await?;
        Ok(UpsertOutcome::Inserted)
    }
}

async fn upsert_frequency_row(
    state: &AppState,
    row: &FrequencySourceRow,
) -> ApiResult<UpsertOutcome> {
    let normalized_name = normalize_name(&row.name);
    if normalized_name.is_empty() {
        return Ok(UpsertOutcome::Ignored);
    }
    let norad = row
        .norad_id
        .as_deref()
        .and_then(|value| value.parse::<i32>().ok());
    let aliases = row
        .callsign
        .as_ref()
        .map(|callsign| split_aliases(Some(callsign)))
        .unwrap_or_default();
    let satellite_id = ensure_satellite(
        state,
        &row.name,
        norad,
        row.satnogs_id.as_deref(),
        row.callsign.as_deref(),
        &aliases,
    )
    .await?;

    let raw = serde_json::to_value(row).unwrap_or_else(|_| json!({}));
    let uplink = row.uplink.as_deref().unwrap_or_default().trim();
    let downlink = row.downlink.as_deref().unwrap_or_default().trim();
    let beacon = row.beacon.as_deref().unwrap_or_default().trim();
    let mode = row.mode.as_deref().unwrap_or_default().trim();
    let callsign = row.callsign.as_deref().unwrap_or_default().trim();
    let existing_id: Option<Uuid> = sqlx::query_scalar(
        r#"
        SELECT id
        FROM satellite_transponders
        WHERE satellite_id = $1
          AND source = 'palewire'
          AND coalesce(uplink, '') = coalesce(NULLIF($2, ''), '')
          AND coalesce(downlink, '') = coalesce(NULLIF($3, ''), '')
          AND coalesce(beacon, '') = coalesce(NULLIF($4, ''), '')
          AND coalesce(mode, '') = coalesce(NULLIF($5, ''), '')
        "#,
    )
    .bind(satellite_id)
    .bind(uplink)
    .bind(downlink)
    .bind(beacon)
    .bind(mode)
    .fetch_optional(&state.pool)
    .await?;

    if let Some(id) = existing_id {
        sqlx::query(
            r#"
            UPDATE satellite_transponders
            SET callsign = COALESCE(NULLIF($2, ''), callsign),
                raw_json = $3,
                updated_at = now()
            WHERE id = $1
            "#,
        )
        .bind(id)
        .bind(callsign)
        .bind(serde_json::to_value(row).unwrap_or_else(|_| json!({})))
        .execute(&state.pool)
        .await?;
        return Ok(UpsertOutcome::Updated);
    }

    sqlx::query(
        r#"
        INSERT INTO satellite_transponders (
            satellite_id, uplink, downlink, beacon, mode, callsign, source, raw_json
        )
        VALUES ($1, NULLIF($2, ''), NULLIF($3, ''), NULLIF($4, ''), NULLIF($5, ''),
                NULLIF($6, ''), 'palewire', $7)
        "#,
    )
    .bind(satellite_id)
    .bind(uplink)
    .bind(downlink)
    .bind(beacon)
    .bind(mode)
    .bind(callsign)
    .bind(raw)
    .execute(&state.pool)
    .await?;

    Ok(UpsertOutcome::Inserted)
}

async fn upsert_amsat_catalog_row(
    state: &AppState,
    row: &AmsatCatalogRow,
) -> ApiResult<UpsertOutcome> {
    let base_name = strip_amsat_mode(row.display_name.as_deref().unwrap_or(&row.name));
    let normalized_name = normalize_name(&base_name);
    if normalized_name.is_empty() {
        return Ok(UpsertOutcome::Ignored);
    }
    let satellite_id = ensure_satellite(state, &base_name, None, None, None, &[]).await?;
    let raw = serde_json::to_value(row).unwrap_or_else(|_| json!({}));
    sqlx::query(
        r#"
        UPDATE satellites
        SET amsat_name = $2,
            amsat_display_name = $3,
            amsat_report_count = $4,
            amsat_latest_reported_at = $5,
            website = COALESCE(NULLIF($6, ''), website),
            raw_json = raw_json || jsonb_build_object('amsat_catalog', $7::jsonb),
            updated_at = now()
        WHERE id = $1
        "#,
    )
    .bind(satellite_id)
    .bind(&row.name)
    .bind(&row.display_name)
    .bind(row.report_count)
    .bind(row.latest_reported_time)
    .bind(&row.website)
    .bind(raw)
    .execute(&state.pool)
    .await?;
    Ok(UpsertOutcome::Updated)
}

async fn upsert_amsat_summary_row(
    state: &AppState,
    row: &AmsatSummaryRow,
) -> ApiResult<UpsertOutcome> {
    let base_name = strip_amsat_mode(row.satellite_display_name.as_deref().unwrap_or(&row.name));
    let satellite_id = if base_name.is_empty() {
        None
    } else {
        Some(ensure_satellite(state, &base_name, None, None, None, &[]).await?)
    };
    let raw = serde_json::to_value(row).unwrap_or_else(|_| json!({}));
    let existing_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM satellite_status_summaries WHERE amsat_name = $1 AND report = $2",
    )
    .bind(&row.name)
    .bind(&row.report)
    .fetch_optional(&state.pool)
    .await?;

    if let Some(id) = existing_id {
        sqlx::query(
            r#"
            UPDATE satellite_status_summaries
            SET satellite_id = COALESCE($2, satellite_id),
                satellite_display_name = $3,
                report_count = $4,
                latest_reported_at = $5,
                raw_json = $6,
                updated_at = now()
            WHERE id = $1
            "#,
        )
        .bind(id)
        .bind(satellite_id)
        .bind(&row.satellite_display_name)
        .bind(row.report_count)
        .bind(row.latest_reported_time)
        .bind(raw)
        .execute(&state.pool)
        .await?;
        Ok(UpsertOutcome::Updated)
    } else {
        sqlx::query(
            r#"
            INSERT INTO satellite_status_summaries (
                satellite_id, amsat_name, satellite_display_name, report,
                report_count, latest_reported_at, raw_json
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(satellite_id)
        .bind(&row.name)
        .bind(&row.satellite_display_name)
        .bind(&row.report)
        .bind(row.report_count)
        .bind(row.latest_reported_time)
        .bind(raw)
        .execute(&state.pool)
        .await?;
        Ok(UpsertOutcome::Inserted)
    }
}

async fn ensure_satellite(
    state: &AppState,
    name: &str,
    norad: Option<i32>,
    satnogs_id: Option<&str>,
    callsign: Option<&str>,
    aliases: &[String],
) -> ApiResult<Uuid> {
    let normalized_name = normalize_name(name);
    let existing_id = find_satellite_id(state, norad, &normalized_name, aliases).await?;
    if let Some(id) = existing_id {
        sqlx::query(
            r#"
            UPDATE satellites
            SET norad_cat_id = COALESCE($2, norad_cat_id),
                satnogs_id = COALESCE(NULLIF($3, ''), satnogs_id),
                callsign = COALESCE(NULLIF($4, ''), callsign),
                aliases = ARRAY(SELECT DISTINCT unnest(aliases || $5::TEXT[])),
                updated_at = now()
            WHERE id = $1
            "#,
        )
        .bind(id)
        .bind(norad)
        .bind(satnogs_id.unwrap_or_default())
        .bind(callsign.unwrap_or_default())
        .bind(aliases)
        .execute(&state.pool)
        .await?;
        return Ok(id);
    }

    sqlx::query_scalar(
        r#"
        INSERT INTO satellites (
            name, display_name, normalized_name, norad_cat_id, satnogs_id, callsign, aliases
        )
        VALUES ($1, $1, $2, $3, NULLIF($4, ''), NULLIF($5, ''), $6)
        RETURNING id
        "#,
    )
    .bind(name)
    .bind(&normalized_name)
    .bind(norad)
    .bind(satnogs_id.unwrap_or_default())
    .bind(callsign.unwrap_or_default())
    .bind(aliases)
    .fetch_one(&state.pool)
    .await
    .map_err(ApiError::Database)
}

async fn find_satellite_id(
    state: &AppState,
    norad: Option<i32>,
    normalized_name: &str,
    aliases: &[String],
) -> ApiResult<Option<Uuid>> {
    if let Some(norad) = norad {
        if let Some(id) = sqlx::query_scalar("SELECT id FROM satellites WHERE norad_cat_id = $1")
            .bind(norad)
            .fetch_optional(&state.pool)
            .await?
        {
            return Ok(Some(id));
        }
    }

    if let Some(id) = sqlx::query_scalar("SELECT id FROM satellites WHERE normalized_name = $1")
        .bind(normalized_name)
        .fetch_optional(&state.pool)
        .await?
    {
        return Ok(Some(id));
    }

    if aliases.is_empty() {
        return Ok(None);
    }
    Ok(sqlx::query_scalar(
        "SELECT id FROM satellites WHERE normalized_name = ANY($1) OR aliases && $2 LIMIT 1",
    )
    .bind(
        aliases
            .iter()
            .map(|alias| normalize_name(alias))
            .collect::<Vec<_>>(),
    )
    .bind(aliases)
    .fetch_optional(&state.pool)
    .await?)
}

fn normalize_page(
    page: Option<i64>,
    page_size: Option<i64>,
    default_size: i64,
) -> ApiResult<(i64, i64, i64)> {
    let page = page.unwrap_or(1).max(1);
    let page_size = page_size.unwrap_or(default_size).clamp(1, 200);
    Ok((page, page_size, (page - 1) * page_size))
}

fn normalize_optional(value: Option<String>) -> Option<String> {
    value
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
}

pub fn normalize_name(value: &str) -> String {
    value
        .trim()
        .to_uppercase()
        .replace("(ZARYA)", "")
        .replace(['_', '-', '[', ']', '/', '(', ')'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn strip_amsat_mode(value: &str) -> String {
    value
        .split('[')
        .next()
        .unwrap_or(value)
        .trim()
        .trim_end_matches('_')
        .to_string()
}

fn split_aliases(value: Option<&str>) -> Vec<String> {
    value
        .unwrap_or_default()
        .split([';', ',', '/'])
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(ToString::to_string)
        .collect()
}

fn resolve_satnogs_image_url(image: Option<&str>) -> Option<String> {
    let image = image?.trim();
    if image.is_empty() {
        return None;
    }
    if image.starts_with("http://") || image.starts_with("https://") {
        return Some(image.to_string());
    }
    Some(format!(
        "https://db-satnogs.freetls.fastly.net/media/{}",
        image.trim_start_matches('/')
    ))
}

#[cfg(test)]
mod tests {
    use super::{normalize_name, strip_amsat_mode};

    #[test]
    fn normalizes_satellite_names_for_matching() {
        assert_eq!(normalize_name("ISS (ZARYA)"), "ISS");
        assert_eq!(normalize_name("AO-7_[U/v]"), "AO 7 U V");
    }

    #[test]
    fn strips_amsat_mode_suffix() {
        assert_eq!(strip_amsat_mode("AO-123 [FM]"), "AO-123");
        assert_eq!(strip_amsat_mode("QO-100_NB"), "QO-100_NB");
    }

    #[test]
    fn resolves_satnogs_media_urls() {
        assert_eq!(
            super::resolve_satnogs_image_url(Some("satellites/prospero.JPG")).as_deref(),
            Some("https://db-satnogs.freetls.fastly.net/media/satellites/prospero.JPG")
        );
        assert_eq!(
            super::resolve_satnogs_image_url(Some("https://example.test/a.jpg")).as_deref(),
            Some("https://example.test/a.jpg")
        );
    }
}
