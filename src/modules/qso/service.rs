use crate::{
    app::AppState,
    error::{ApiError, ApiResult},
    response::PageData,
};
use chrono::{DateTime, Duration, NaiveDate, NaiveTime, TimeZone, Utc};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use uuid::Uuid;

use super::models::{
    AdifImportRequest, AdifImportResult, DynamicQslLinkRequest, QslLinkResponse, QslPublicPage,
    QslPublicQsoItem, QslReceiptRequest, QslReceiptResult, QsoLogItem, QsoLogQuery, QsoLogRequest,
    QsoLogUpdateRequest, QsoSyncRequest, QsoSyncResult, QuickQsoParseRequest, QuickQsoParseResult,
};

const DEFAULT_PAGE_SIZE: i64 = 50;
const MAX_PAGE_SIZE: i64 = 200;

pub async fn list_qso_logs(
    state: &AppState,
    user_id: Uuid,
    query: QsoLogQuery,
) -> ApiResult<PageData<QsoLogItem>> {
    let (page, page_size, offset) = normalize_page(query.page, query.page_size)?;
    let q = normalize_optional(query.q).map(|value| format!("%{value}%"));

    let total: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM qso_logs
        WHERE user_id = $1
          AND deleted_at IS NULL
          AND ($2::TIMESTAMPTZ IS NULL OR date_time >= $2)
          AND ($3::TIMESTAMPTZ IS NULL OR date_time <= $3)
          AND ($4::TEXT IS NULL OR callsign ILIKE $4 OR sat_name ILIKE $4 OR notes ILIKE $4)
        "#,
    )
    .bind(user_id)
    .bind(query.from)
    .bind(query.to)
    .bind(&q)
    .fetch_one(&state.pool)
    .await?;

    let items = sqlx::query_as::<_, QsoLogItem>(&qso_select_sql(
        r#"
        WHERE user_id = $1
          AND deleted_at IS NULL
          AND ($2::TIMESTAMPTZ IS NULL OR date_time >= $2)
          AND ($3::TIMESTAMPTZ IS NULL OR date_time <= $3)
          AND ($4::TEXT IS NULL OR callsign ILIKE $4 OR sat_name ILIKE $4 OR notes ILIKE $4)
        ORDER BY date_time DESC
        LIMIT $5 OFFSET $6
        "#,
    ))
    .bind(user_id)
    .bind(query.from)
    .bind(query.to)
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

pub async fn create_qso_log(
    state: &AppState,
    user_id: Uuid,
    request: QsoLogRequest,
) -> ApiResult<QsoLogItem> {
    validate_qso_request(&request)?;
    let id = request.id.unwrap_or_else(Uuid::new_v4);
    sqlx::query(
        r#"
        INSERT INTO qso_logs (
            id, user_id, date_time, callsign, station_callsign, country, band,
            mode, frequency, report, rst_sent, rst_received, grid, sat_name,
            prop_mode, notes, client_updated_at
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
        ON CONFLICT (id) DO UPDATE SET
            date_time = EXCLUDED.date_time,
            callsign = EXCLUDED.callsign,
            station_callsign = EXCLUDED.station_callsign,
            country = EXCLUDED.country,
            band = EXCLUDED.band,
            mode = EXCLUDED.mode,
            frequency = EXCLUDED.frequency,
            report = EXCLUDED.report,
            rst_sent = EXCLUDED.rst_sent,
            rst_received = EXCLUDED.rst_received,
            grid = EXCLUDED.grid,
            sat_name = EXCLUDED.sat_name,
            prop_mode = EXCLUDED.prop_mode,
            notes = EXCLUDED.notes,
            client_updated_at = EXCLUDED.client_updated_at,
            deleted_at = NULL,
            updated_at = now()
        "#,
    )
    .bind(id)
    .bind(user_id)
    .bind(request.date_time)
    .bind(normalize_callsign(&request.callsign))
    .bind(normalize_optional(request.station_callsign))
    .bind(normalize_optional(request.country))
    .bind(normalize_required(request.band))
    .bind(normalize_required(request.mode))
    .bind(normalize_required(request.frequency))
    .bind(normalize_optional(request.report))
    .bind(normalize_optional(request.rst_sent))
    .bind(normalize_optional(request.rst_received))
    .bind(normalize_optional(request.grid))
    .bind(normalize_optional(request.sat_name).map(|value| value.to_uppercase()))
    .bind(normalize_optional(request.prop_mode).map(|value| value.to_uppercase()))
    .bind(normalize_optional(request.notes))
    .bind(request.client_updated_at)
    .execute(&state.pool)
    .await?;

    get_owned_qso(state, user_id, id).await
}

pub async fn update_qso_log(
    state: &AppState,
    user_id: Uuid,
    id: Uuid,
    request: QsoLogUpdateRequest,
) -> ApiResult<QsoLogItem> {
    sqlx::query(
        r#"
        UPDATE qso_logs SET
            date_time = COALESCE($3, date_time),
            callsign = COALESCE($4, callsign),
            station_callsign = COALESCE($5, station_callsign),
            country = COALESCE($6, country),
            band = COALESCE($7, band),
            mode = COALESCE($8, mode),
            frequency = COALESCE($9, frequency),
            report = COALESCE($10, report),
            rst_sent = COALESCE($11, rst_sent),
            rst_received = COALESCE($12, rst_received),
            grid = COALESCE($13, grid),
            sat_name = COALESCE($14, sat_name),
            prop_mode = COALESCE($15, prop_mode),
            notes = COALESCE($16, notes),
            qsl_status = COALESCE($17, qsl_status),
            client_updated_at = COALESCE($18, client_updated_at),
            updated_at = now()
        WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL
        "#,
    )
    .bind(id)
    .bind(user_id)
    .bind(request.date_time)
    .bind(request.callsign.map(|value| normalize_callsign(&value)))
    .bind(normalize_optional(request.station_callsign))
    .bind(normalize_optional(request.country))
    .bind(request.band.map(normalize_required))
    .bind(request.mode.map(normalize_required))
    .bind(request.frequency.map(normalize_required))
    .bind(normalize_optional(request.report))
    .bind(normalize_optional(request.rst_sent))
    .bind(normalize_optional(request.rst_received))
    .bind(normalize_optional(request.grid))
    .bind(normalize_optional(request.sat_name).map(|value| value.to_uppercase()))
    .bind(normalize_optional(request.prop_mode).map(|value| value.to_uppercase()))
    .bind(normalize_optional(request.notes))
    .bind(normalize_optional(request.qsl_status))
    .bind(request.client_updated_at)
    .execute(&state.pool)
    .await?;

    get_owned_qso(state, user_id, id).await
}

pub async fn delete_qso_log(state: &AppState, user_id: Uuid, id: Uuid) -> ApiResult<()> {
    let result = sqlx::query(
        r#"
        UPDATE qso_logs
        SET deleted_at = now(), updated_at = now()
        WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL
        "#,
    )
    .bind(id)
    .bind(user_id)
    .execute(&state.pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::NotFound("通联记录不存在".to_string()));
    }
    Ok(())
}

pub async fn sync_qso_logs(
    state: &AppState,
    user_id: Uuid,
    request: QsoSyncRequest,
) -> ApiResult<QsoSyncResult> {
    let mut inserted = 0;
    let mut updated = 0;
    let mut skipped = 0;
    let mut items = Vec::new();

    for log in request.logs {
        let id = log.id.unwrap_or_else(Uuid::new_v4);
        let existing_updated_at = sqlx::query_scalar::<_, Option<DateTime<Utc>>>(
            "SELECT client_updated_at FROM qso_logs WHERE id = $1 AND user_id = $2",
        )
        .bind(id)
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await?
        .flatten();
        if let (Some(existing), Some(incoming)) = (existing_updated_at, log.client_updated_at) {
            if existing > incoming {
                skipped += 1;
                continue;
            }
        }

        let created = existing_updated_at.is_none();
        let item = create_qso_log(
            state,
            user_id,
            QsoLogRequest {
                id: Some(id),
                ..log
            },
        )
        .await?;
        if created {
            inserted += 1;
        } else {
            updated += 1;
        }
        items.push(item);
    }

    Ok(QsoSyncResult {
        inserted,
        updated,
        skipped,
        items,
    })
}

pub async fn import_adif(
    state: &AppState,
    user_id: Uuid,
    request: AdifImportRequest,
) -> ApiResult<AdifImportResult> {
    let logs = parse_adif(&request.adif)?;
    let mut items = Vec::new();
    for log in logs {
        items.push(create_qso_log(state, user_id, log).await?);
    }
    Ok(AdifImportResult {
        imported: items.len() as i64,
        items,
    })
}

pub async fn export_adif(state: &AppState, user_id: Uuid) -> ApiResult<String> {
    let items = list_qso_logs(
        state,
        user_id,
        QsoLogQuery {
            q: None,
            from: None,
            to: None,
            page: Some(1),
            page_size: Some(10_000),
        },
    )
    .await?
    .items;
    Ok(to_adif(&items))
}

pub fn parse_quick_qso(request: QuickQsoParseRequest) -> ApiResult<QuickQsoParseResult> {
    let tokens = request
        .text
        .split_whitespace()
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect::<Vec<_>>();
    if tokens.is_empty() {
        return Err(ApiError::BadRequest("请输入通联内容".to_string()));
    }

    let mut date = None;
    let mut callsign = None;
    let mut sat_name = None;
    let mut saw_qso = false;
    for token in tokens {
        let upper = token.to_uppercase();
        if upper == "QSO" {
            saw_qso = true;
            continue;
        }
        if date.is_none() && upper.len() == 8 && upper.chars().all(|ch| ch.is_ascii_digit()) {
            date = Some(format!(
                "{}-{}-{}",
                &upper[0..4],
                &upper[4..6],
                &upper[6..8]
            ));
            continue;
        }
        if sat_name.is_none() && looks_like_satellite(&upper) {
            sat_name = Some(upper);
            continue;
        }
        if callsign.is_none() && looks_like_callsign(&upper) {
            callsign = Some(upper);
        }
    }

    Ok(QuickQsoParseResult {
        confidence: if date.is_some() && callsign.is_some() && saw_qso {
            0.9
        } else {
            0.55
        },
        date,
        callsign,
        sat_name,
        prop_mode: Some("SAT".to_string()).filter(|_| saw_qso),
    })
}

pub async fn create_static_qsl_link(
    state: &AppState,
    user_id: Uuid,
    qso_id: Uuid,
) -> ApiResult<QslLinkResponse> {
    let qso = get_owned_qso(state, user_id, qso_id).await?;
    let token = new_token();
    sqlx::query(
        r#"
        INSERT INTO qsl_static_links (qso_id, user_id, token)
        VALUES ($1, $2, $3)
        "#,
    )
    .bind(qso_id)
    .bind(user_id)
    .bind(&token)
    .execute(&state.pool)
    .await?;

    let qsl_status = if qso.qsl_status == "received" {
        qso.qsl_status
    } else {
        sqlx::query(
            r#"
            UPDATE qso_logs
            SET qsl_status = 'pending', updated_at = now()
            WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL AND qsl_status <> 'received'
            "#,
        )
        .bind(qso_id)
        .bind(user_id)
        .execute(&state.pool)
        .await?;
        "pending".to_string()
    };

    Ok(QslLinkResponse {
        url: format!("/api/v1/qsl/static/{token}"),
        token,
        verifier_required: false,
        verifier_code: None,
        verifier_expires_at: None,
        qsl_status: Some(qsl_status),
    })
}

pub async fn upsert_dynamic_qsl_link(
    state: &AppState,
    user_id: Uuid,
    request: DynamicQslLinkRequest,
) -> ApiResult<QslLinkResponse> {
    let token = new_token();
    let verifier_code = request.verifier_required.then(generate_verifier_code);
    let verifier_expires_at = verifier_code
        .as_ref()
        .map(|_| Utc::now() + Duration::minutes(10));
    let verifier_hash = verifier_code.as_deref().map(hash_secret);
    sqlx::query(
        r#"
        INSERT INTO qsl_dynamic_links (
            user_id, token, verifier_code_hash, verifier_code_expires_at, verifier_required
        )
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (user_id)
        DO UPDATE SET
            verifier_code_hash = EXCLUDED.verifier_code_hash,
            verifier_code_expires_at = EXCLUDED.verifier_code_expires_at,
            verifier_required = EXCLUDED.verifier_required,
            is_active = TRUE,
            updated_at = now()
        "#,
    )
    .bind(user_id)
    .bind(&token)
    .bind(&verifier_hash)
    .bind(verifier_expires_at)
    .bind(request.verifier_required)
    .execute(&state.pool)
    .await?;

    let stored_token =
        sqlx::query_scalar::<_, String>("SELECT token FROM qsl_dynamic_links WHERE user_id = $1")
            .bind(user_id)
            .fetch_one(&state.pool)
            .await?;
    let path = format!("/api/v1/qsl/dynamic/{stored_token}");
    let url = request
        .base_url
        .and_then(|value| normalize_optional(Some(value)))
        .map(|base| {
            format!(
                "{}/{}",
                base.trim_end_matches('/'),
                path.trim_start_matches('/')
            )
        })
        .unwrap_or(path);
    Ok(QslLinkResponse {
        token: stored_token,
        url,
        verifier_required: request.verifier_required,
        verifier_code,
        verifier_expires_at,
        qsl_status: None,
    })
}

pub async fn get_static_qsl_page(state: &AppState, token: String) -> ApiResult<QslPublicPage> {
    let item = sqlx::query_as::<_, QslPublicQsoItem>(
        r#"
        SELECT q.id, q.date_time, q.callsign, q.band, q.mode, q.frequency, q.sat_name, q.prop_mode
        FROM qsl_static_links l
        JOIN qso_logs q ON q.id = l.qso_id AND q.user_id = l.user_id
        WHERE l.token = $1 AND q.deleted_at IS NULL
        "#,
    )
    .bind(token)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::NotFound("QSL 链接不存在".to_string()))?;
    Ok(QslPublicPage {
        link_type: "static".to_string(),
        verifier_required: false,
        items: vec![item],
    })
}

pub async fn get_dynamic_qsl_page(
    state: &AppState,
    token: String,
    verifier_code: Option<String>,
) -> ApiResult<QslPublicPage> {
    let (user_id, verifier_required, verifier_hash, verifier_expires_at): (
        Uuid,
        bool,
        Option<String>,
        Option<DateTime<Utc>>,
    ) = sqlx::query_as(
        r#"
            SELECT user_id, verifier_required, verifier_code_hash, verifier_code_expires_at
            FROM qsl_dynamic_links
            WHERE token = $1 AND is_active = TRUE
            "#,
    )
    .bind(&token)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::NotFound("QSL 链接不存在".to_string()))?;
    if verifier_required
        && !verify_code(
            verifier_hash.as_deref(),
            verifier_expires_at,
            verifier_code.as_deref(),
        )
    {
        return Ok(QslPublicPage {
            link_type: "dynamic".to_string(),
            verifier_required: true,
            items: vec![],
        });
    }
    let items = pending_qsl_items(state, user_id).await?;
    Ok(QslPublicPage {
        link_type: "dynamic".to_string(),
        verifier_required,
        items,
    })
}

pub async fn confirm_static_qsl(
    state: &AppState,
    token: String,
    request: QslReceiptRequest,
) -> ApiResult<QslReceiptResult> {
    let (user_id, qso_id): (Uuid, Uuid) =
        sqlx::query_as("SELECT user_id, qso_id FROM qsl_static_links WHERE token = $1")
            .bind(&token)
            .fetch_optional(&state.pool)
            .await?
            .ok_or_else(|| ApiError::NotFound("QSL 链接不存在".to_string()))?;
    confirm_qsls(
        state,
        user_id,
        vec![qso_id],
        "static",
        &token,
        false,
        request,
    )
    .await
}

pub async fn confirm_dynamic_qsl(
    state: &AppState,
    token: String,
    request: QslReceiptRequest,
) -> ApiResult<QslReceiptResult> {
    let (user_id, verifier_required, verifier_hash, verifier_expires_at): (
        Uuid,
        bool,
        Option<String>,
        Option<DateTime<Utc>>,
    ) = sqlx::query_as(
        r#"
            SELECT user_id, verifier_required, verifier_code_hash, verifier_code_expires_at
            FROM qsl_dynamic_links
            WHERE token = $1 AND is_active = TRUE
            "#,
    )
    .bind(&token)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::NotFound("QSL 链接不存在".to_string()))?;
    if verifier_required
        && !verify_code(
            verifier_hash.as_deref(),
            verifier_expires_at,
            request.verifier_code.as_deref(),
        )
    {
        return Err(ApiError::Forbidden("验证码不正确".to_string()));
    }
    let qso_ids = match request.qso_ids.clone() {
        Some(ids) if !ids.is_empty() => ids,
        _ => pending_qsl_items(state, user_id)
            .await?
            .into_iter()
            .map(|item| item.id)
            .collect(),
    };
    confirm_qsls(
        state,
        user_id,
        qso_ids,
        "dynamic",
        &token,
        verifier_required,
        request,
    )
    .await
}

async fn confirm_qsls(
    state: &AppState,
    user_id: Uuid,
    qso_ids: Vec<Uuid>,
    link_type: &str,
    token: &str,
    verifier_used: bool,
    request: QslReceiptRequest,
) -> ApiResult<QslReceiptResult> {
    if qso_ids.is_empty() {
        return Ok(QslReceiptResult { confirmed: 0 });
    }
    let mut tx = state.pool.begin().await?;
    let mut confirmed = 0;
    for qso_id in qso_ids {
        let updated = sqlx::query(
            r#"
            UPDATE qso_logs
            SET qsl_status = 'received', updated_at = now()
            WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL
            "#,
        )
        .bind(qso_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if updated == 0 {
            continue;
        }
        confirmed += 1;
        sqlx::query(
            r#"
            INSERT INTO qsl_receipts (
                user_id, qso_id, link_type, link_token, verifier_used, confirmer_callsign, note
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(user_id)
        .bind(qso_id)
        .bind(link_type)
        .bind(token)
        .bind(verifier_used)
        .bind(
            request
                .confirmer_callsign
                .as_deref()
                .map(normalize_callsign),
        )
        .bind(normalize_optional(request.note.clone()))
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(QslReceiptResult { confirmed })
}

async fn get_owned_qso(state: &AppState, user_id: Uuid, id: Uuid) -> ApiResult<QsoLogItem> {
    sqlx::query_as::<_, QsoLogItem>(&qso_select_sql(
        "WHERE user_id = $1 AND id = $2 AND deleted_at IS NULL",
    ))
    .bind(user_id)
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::NotFound("通联记录不存在".to_string()))
}

async fn pending_qsl_items(state: &AppState, user_id: Uuid) -> ApiResult<Vec<QslPublicQsoItem>> {
    Ok(sqlx::query_as::<_, QslPublicQsoItem>(
        r#"
        SELECT id, date_time, callsign, band, mode, frequency, sat_name, prop_mode
        FROM qso_logs
        WHERE user_id = $1 AND deleted_at IS NULL AND qsl_status <> 'received'
        ORDER BY date_time DESC
        LIMIT 200
        "#,
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await?)
}

fn qso_select_sql(where_clause: &str) -> String {
    format!(
        r#"
        SELECT id, date_time, callsign, station_callsign, country, band, mode,
               frequency, report, rst_sent, rst_received, grid, sat_name,
               prop_mode, notes, qsl_status, lotw_status, cloudlog_status,
               clublog_status, qrz_status, client_updated_at, created_at, updated_at
        FROM qso_logs
        {where_clause}
        "#
    )
}

fn normalize_page(page: Option<i64>, page_size: Option<i64>) -> ApiResult<(i64, i64, i64)> {
    let page = page.unwrap_or(1).max(1);
    let page_size = page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    Ok((page, page_size, (page - 1) * page_size))
}

fn normalize_optional(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn normalize_required(value: String) -> String {
    value.trim().to_uppercase()
}

fn normalize_callsign(value: &str) -> String {
    value.trim().to_uppercase()
}

fn validate_qso_request(request: &QsoLogRequest) -> ApiResult<()> {
    if request.callsign.trim().is_empty()
        || request.band.trim().is_empty()
        || request.mode.trim().is_empty()
        || request.frequency.trim().is_empty()
    {
        return Err(ApiError::BadRequest("缺少必要通联字段".to_string()));
    }
    Ok(())
}

fn looks_like_callsign(value: &str) -> bool {
    value.len() >= 3
        && value.len() <= 12
        && value.chars().any(|ch| ch.is_ascii_digit())
        && value.chars().any(|ch| ch.is_ascii_alphabetic())
}

fn looks_like_satellite(value: &str) -> bool {
    value.contains('-') || matches!(value, "ISS" | "SO50" | "SO-50")
}

fn new_token() -> String {
    Uuid::new_v4().simple().to_string()
}

fn generate_verifier_code() -> String {
    let random = Uuid::new_v4().simple().to_string();
    let seed = u32::from_str_radix(&random[0..8], 16).unwrap_or_default();
    format!("{:06}", seed % 1_000_000)
}

fn hash_secret(value: &str) -> String {
    let digest = Sha256::digest(value.trim().as_bytes());
    format!("{digest:x}")
}

fn verify_code(
    expected_hash: Option<&str>,
    expires_at: Option<DateTime<Utc>>,
    value: Option<&str>,
) -> bool {
    match (expected_hash, expires_at, value) {
        (Some(expected), Some(expires_at), Some(value)) if expires_at > Utc::now() => {
            hash_secret(value) == expected
        }
        (None, _, _) => true,
        _ => false,
    }
}

fn parse_adif(adif: &str) -> ApiResult<Vec<QsoLogRequest>> {
    let mut records = Vec::new();
    for raw_record in split_adif_records(adif) {
        let fields = parse_adif_fields(raw_record);
        if fields.is_empty() || !fields.contains_key("CALL") {
            continue;
        }
        let date_time = parse_adif_datetime(&fields)?;
        records.push(QsoLogRequest {
            id: None,
            date_time,
            callsign: fields.get("CALL").cloned().unwrap_or_default(),
            station_callsign: fields.get("STATION_CALLSIGN").cloned(),
            country: fields.get("COUNTRY").cloned(),
            band: fields.get("BAND").cloned().unwrap_or_default(),
            mode: fields.get("MODE").cloned().unwrap_or_default(),
            frequency: fields
                .get("FREQ")
                .or_else(|| fields.get("FREQ_RX"))
                .cloned()
                .unwrap_or_default(),
            report: fields.get("RST_SENT").cloned(),
            rst_sent: fields.get("RST_SENT").cloned(),
            rst_received: fields.get("RST_RCVD").cloned(),
            grid: fields.get("GRIDSQUARE").cloned(),
            sat_name: fields.get("SAT_NAME").cloned(),
            prop_mode: fields.get("PROP_MODE").cloned(),
            notes: fields.get("NOTES").cloned(),
            client_updated_at: Some(Utc::now()),
        });
    }
    Ok(records)
}

fn split_adif_records(adif: &str) -> Vec<&str> {
    let mut records = Vec::new();
    let lower = adif.to_lowercase();
    let mut start = 0;
    while let Some(relative_end) = lower[start..].find("<eor>") {
        let end = start + relative_end;
        records.push(&adif[start..end]);
        start = end + "<eor>".len();
    }
    records
}

fn parse_adif_fields(record: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    let bytes = record.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'<' {
            index += 1;
            continue;
        }
        let Some(end) = record[index..].find('>') else {
            break;
        };
        let tag = &record[index + 1..index + end];
        let mut parts = tag.split(':');
        let name = parts.next().unwrap_or_default().trim().to_uppercase();
        let len = parts
            .next()
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(0);
        let value_start = index + end + 1;
        let value_end = (value_start + len).min(record.len());
        if !name.is_empty() && len > 0 && value_start <= record.len() {
            fields.insert(name, record[value_start..value_end].trim().to_string());
        }
        index = value_end;
    }
    fields
}

fn parse_adif_datetime(fields: &HashMap<String, String>) -> ApiResult<DateTime<Utc>> {
    let date = fields
        .get("QSO_DATE")
        .ok_or_else(|| ApiError::BadRequest("ADIF 缺少 QSO_DATE".to_string()))?;
    let time = fields
        .get("TIME_ON")
        .cloned()
        .unwrap_or_else(|| "000000".to_string());
    let naive_date = NaiveDate::parse_from_str(date, "%Y%m%d")
        .map_err(|_| ApiError::BadRequest("ADIF QSO_DATE 格式错误".to_string()))?;
    let normalized_time = if time.len() >= 6 {
        time[0..6].to_string()
    } else {
        format!("{time:0<6}")
    };
    let naive_time = NaiveTime::parse_from_str(&normalized_time, "%H%M%S")
        .map_err(|_| ApiError::BadRequest("ADIF TIME_ON 格式错误".to_string()))?;
    Ok(Utc.from_utc_datetime(&naive_date.and_time(naive_time)))
}

fn to_adif(items: &[QsoLogItem]) -> String {
    let mut output = String::from("Generated by Beacon Toolkit\n<EOH>\n");
    for item in items {
        push_adif(&mut output, "CALL", &item.callsign);
        push_adif(
            &mut output,
            "QSO_DATE",
            &item.date_time.format("%Y%m%d").to_string(),
        );
        push_adif(
            &mut output,
            "TIME_ON",
            &item.date_time.format("%H%M%S").to_string(),
        );
        push_adif(&mut output, "BAND", &item.band);
        push_adif(&mut output, "MODE", &item.mode);
        push_adif(&mut output, "FREQ", &item.frequency);
        if let Some(value) = &item.station_callsign {
            push_adif(&mut output, "STATION_CALLSIGN", value);
        }
        if let Some(value) = &item.rst_sent {
            push_adif(&mut output, "RST_SENT", value);
        }
        if let Some(value) = &item.rst_received {
            push_adif(&mut output, "RST_RCVD", value);
        }
        if let Some(value) = &item.grid {
            push_adif(&mut output, "GRIDSQUARE", value);
        }
        if let Some(value) = &item.sat_name {
            push_adif(&mut output, "SAT_NAME", value);
        }
        if let Some(value) = &item.prop_mode {
            push_adif(&mut output, "PROP_MODE", value);
        }
        output.push_str("<EOR>\n");
    }
    output
}

fn push_adif(output: &mut String, name: &str, value: &str) {
    output.push_str(&format!("<{name}:{}>{value}", value.len()));
}
