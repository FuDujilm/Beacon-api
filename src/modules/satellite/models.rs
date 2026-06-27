use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Deserialize, IntoParams)]
pub struct SatelliteQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub updated_since: Option<DateTime<Utc>>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct SatelliteUpdatesQuery {
    pub since: DateTime<Utc>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct SatelliteItem {
    pub id: Uuid,
    pub name: String,
    pub display_name: String,
    pub norad_cat_id: Option<i32>,
    pub satnogs_id: Option<String>,
    pub callsign: Option<String>,
    pub aliases: Vec<String>,
    pub status: Option<String>,
    pub countries: Option<String>,
    pub operator: Option<String>,
    pub website: Option<String>,
    pub image_url: Option<String>,
    pub amsat_name: Option<String>,
    pub amsat_display_name: Option<String>,
    pub amsat_report_count: Option<i32>,
    pub amsat_latest_reported_at: Option<DateTime<Utc>>,
    pub source_updated_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct SatelliteTransponderItem {
    pub id: Uuid,
    pub satellite_id: Uuid,
    pub uplink: Option<String>,
    pub downlink: Option<String>,
    pub beacon: Option<String>,
    pub mode: Option<String>,
    pub callsign: Option<String>,
    pub source: String,
    pub is_active: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct SatelliteStatusSummaryItem {
    pub id: Uuid,
    pub satellite_id: Option<Uuid>,
    pub amsat_name: String,
    pub satellite_display_name: Option<String>,
    pub report: String,
    pub report_label: String,
    pub status_level: String,
    pub is_positive: bool,
    pub report_count: i32,
    pub latest_reported_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SatelliteDetail {
    pub satellite: SatelliteItem,
    pub transponders: Vec<SatelliteTransponderItem>,
    pub status_summaries: Vec<SatelliteStatusSummaryItem>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct SatelliteSyncStatus {
    pub id: Uuid,
    pub source: String,
    pub status: String,
    pub fetched_count: i32,
    pub inserted_count: i32,
    pub updated_count: i32,
    pub ignored_count: i32,
    pub error: Option<String>,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SatelliteSyncResult {
    pub run_id: Uuid,
    pub fetched_count: i32,
    pub inserted_count: i32,
    pub updated_count: i32,
    pub ignored_count: i32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct FrequencySourceRow {
    pub name: String,
    pub norad_id: Option<String>,
    pub uplink: Option<String>,
    pub downlink: Option<String>,
    pub beacon: Option<String>,
    pub mode: Option<String>,
    pub callsign: Option<String>,
    pub satnogs_id: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SatnogsSourceRow {
    pub sat_id: Option<String>,
    pub norad_cat_id: Option<f64>,
    pub name: String,
    pub names: Option<String>,
    pub image: Option<String>,
    pub status: Option<String>,
    pub decayed: Option<DateTime<Utc>>,
    pub launched: Option<DateTime<Utc>>,
    pub website: Option<String>,
    pub operator: Option<String>,
    pub countries: Option<String>,
    pub updated: Option<DateTime<Utc>>,
    #[serde(default)]
    pub telemetries: Vec<Value>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AmsatEnvelope<T> {
    pub data: Vec<T>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AmsatCatalogRow {
    pub name: String,
    pub display_name: Option<String>,
    pub website: Option<String>,
    pub report_count: Option<i32>,
    pub latest_reported_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AmsatSummaryRow {
    pub name: String,
    pub satellite_display_name: Option<String>,
    pub report: String,
    pub report_count: i32,
    pub latest_reported_time: Option<DateTime<Utc>>,
}
