use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Deserialize, IntoParams)]
pub struct QsoLogQuery {
    pub q: Option<String>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow, Clone)]
pub struct QsoLogItem {
    pub id: Uuid,
    pub date_time: DateTime<Utc>,
    pub callsign: String,
    pub station_callsign: Option<String>,
    pub country: Option<String>,
    pub band: String,
    pub mode: String,
    pub frequency: String,
    pub report: Option<String>,
    pub rst_sent: Option<String>,
    pub rst_received: Option<String>,
    pub grid: Option<String>,
    pub sat_name: Option<String>,
    pub prop_mode: Option<String>,
    pub notes: Option<String>,
    pub qso_confirm_status: String,
    pub qsl_status: String,
    pub lotw_status: String,
    pub cloudlog_status: String,
    pub clublog_status: String,
    pub qrz_status: String,
    pub client_updated_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct QsoLogRequest {
    pub id: Option<Uuid>,
    pub date_time: DateTime<Utc>,
    pub callsign: String,
    pub station_callsign: Option<String>,
    pub country: Option<String>,
    pub band: String,
    pub mode: String,
    pub frequency: String,
    pub report: Option<String>,
    pub rst_sent: Option<String>,
    pub rst_received: Option<String>,
    pub grid: Option<String>,
    pub sat_name: Option<String>,
    pub prop_mode: Option<String>,
    pub notes: Option<String>,
    pub client_updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct QsoLogUpdateRequest {
    pub date_time: Option<DateTime<Utc>>,
    pub callsign: Option<String>,
    pub station_callsign: Option<String>,
    pub country: Option<String>,
    pub band: Option<String>,
    pub mode: Option<String>,
    pub frequency: Option<String>,
    pub report: Option<String>,
    pub rst_sent: Option<String>,
    pub rst_received: Option<String>,
    pub grid: Option<String>,
    pub sat_name: Option<String>,
    pub prop_mode: Option<String>,
    pub notes: Option<String>,
    pub qso_confirm_status: Option<String>,
    pub qsl_status: Option<String>,
    pub client_updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct QsoConfirmRequest {
    pub confirmer_callsign: Option<String>,
    pub note: Option<String>,
    pub counterparty_email: Option<String>,
    pub base_url: Option<String>,
    pub api_base_url: Option<String>,
    pub smtp: Option<SmtpConfig>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ManualConfirmRequest {
    pub note: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema, Clone)]
pub struct SmtpConfig {
    pub host: String,
    pub port: Option<u16>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub from_email: String,
    pub from_name: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct QsoConfirmLinkResponse {
    pub token: String,
    pub url: String,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct QsoConfirmResult {
    pub status: String,
    pub message: String,
    pub qso: QsoLogItem,
    pub matched_qso: Option<QsoLogItem>,
    pub link: Option<QsoConfirmLinkResponse>,
    pub email_sent: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct QsoConfirmPublicPage {
    pub token: String,
    pub qso: QslPublicQsoItem,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct QsoConfirmPublicRequest {
    pub confirmer_callsign: String,
    pub note: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct QsoConfirmPublicResult {
    pub confirmed: bool,
    pub qso: QsoLogItem,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct UserNotificationItem {
    pub id: Uuid,
    pub type_name: String,
    pub title: String,
    pub body: Option<String>,
    pub resource_type: Option<String>,
    pub resource_id: Option<Uuid>,
    pub read_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct QsoSyncRequest {
    pub logs: Vec<QsoLogRequest>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct QsoSyncResult {
    pub inserted: i64,
    pub updated: i64,
    pub skipped: i64,
    pub items: Vec<QsoLogItem>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AdifImportRequest {
    pub adif: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdifImportResult {
    pub imported: i64,
    pub items: Vec<QsoLogItem>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct QuickQsoParseRequest {
    pub text: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct QuickQsoParseResult {
    pub date: Option<String>,
    pub callsign: Option<String>,
    pub sat_name: Option<String>,
    pub prop_mode: Option<String>,
    pub confidence: f32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct QslLinkResponse {
    pub token: String,
    pub url: String,
    pub verifier_required: bool,
    pub verifier_code: Option<String>,
    pub verifier_expires_at: Option<DateTime<Utc>>,
    pub qsl_status: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DynamicQslLinkRequest {
    pub verifier_required: bool,
    pub base_url: Option<String>,
    pub verifier_valid_days: Option<i64>,
    pub verifier_never_expires: Option<bool>,
    pub verifier_code: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct QslPublicQuery {
    pub verifier_code: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct QslPublicQsoItem {
    pub id: Uuid,
    pub date_time: DateTime<Utc>,
    pub callsign: String,
    pub station_callsign: Option<String>,
    pub band: String,
    pub mode: String,
    pub frequency: String,
    pub sat_name: Option<String>,
    pub prop_mode: Option<String>,
    pub qso_confirm_status: String,
    pub qsl_status: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct QslPublicPage {
    pub link_type: String,
    pub verifier_required: bool,
    pub items: Vec<QslPublicQsoItem>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct QslReceiptRequest {
    pub qso_ids: Option<Vec<Uuid>>,
    pub verifier_code: Option<String>,
    pub confirmer_callsign: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct QslReceiptResult {
    pub confirmed: i64,
}
