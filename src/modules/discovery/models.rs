use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Deserialize, IntoParams)]
pub struct FeedQuery {
    #[serde(rename = "type")]
    pub content_type: Option<String>,
    pub province: Option<String>,
    pub city: Option<String>,
    pub source_id: Option<Uuid>,
    pub source: Option<String>,
    pub exam_level: Option<String>,
    pub tag: Option<String>,
    pub q: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct FeedUpdatesQuery {
    pub since: DateTime<Utc>,
    #[serde(rename = "type")]
    pub content_type: Option<String>,
    pub province: Option<String>,
    pub city: Option<String>,
    pub source_id: Option<Uuid>,
    pub source: Option<String>,
    pub exam_level: Option<String>,
    pub tag: Option<String>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ExamQuery {
    pub province: Option<String>,
    pub city: Option<String>,
    pub source_id: Option<Uuid>,
    pub source: Option<String>,
    pub exam_level: Option<String>,
    pub tag: Option<String>,
    pub status: Option<String>,
    pub q: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct AdminEventQuery {
    pub review_status: Option<String>,
    #[serde(rename = "type")]
    pub content_type: Option<String>,
    pub province: Option<String>,
    pub source_id: Option<Uuid>,
    pub source: Option<String>,
    pub exam_level: Option<String>,
    pub tag: Option<String>,
    pub q: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct FeedItem {
    pub id: Uuid,
    pub content_type: String,
    pub title: String,
    pub province: Option<String>,
    pub city: Option<String>,
    pub summary: Option<String>,
    pub source_id: Option<Uuid>,
    pub source_name: String,
    pub source_url: String,
    pub exam_level: Option<String>,
    pub is_expired: bool,
    pub tags: Vec<String>,
    pub published_at: Option<DateTime<Utc>>,
    pub fetched_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct FeedDetail {
    pub id: Uuid,
    pub content_type: String,
    pub title: String,
    pub province: Option<String>,
    pub city: Option<String>,
    pub exam_level: Option<String>,
    pub status: String,
    pub registration_start: Option<DateTime<Utc>>,
    pub registration_end: Option<DateTime<Utc>>,
    pub exam_time: Option<DateTime<Utc>>,
    pub venue: Option<String>,
    pub signup_url: Option<String>,
    pub is_expired: bool,
    pub source_name: String,
    pub source_url: String,
    pub summary: Option<String>,
    pub tags: Vec<String>,
    pub confidence: f32,
    pub published_at: Option<DateTime<Utc>>,
    pub fetched_at: DateTime<Utc>,
    pub disclaimer: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SyncResult {
    pub source_id: Uuid,
    pub fetched_count: i64,
    pub inserted_count: i64,
    pub updated_count: i64,
    pub ignored_count: i64,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct ExamSourceItem {
    pub id: Uuid,
    pub name: String,
    pub url: String,
    pub source_type: String,
    pub content_type: String,
    pub province: Option<String>,
    pub city: Option<String>,
    pub organization: Option<String>,
    pub enabled: bool,
    pub parser_key: String,
    pub last_synced_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ReviewEventRequest {
    pub review_status: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LlmSettingsResponse {
    pub api_base_url: String,
    pub model: String,
    pub api_key_configured: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateLlmSettingsRequest {
    pub api_base_url: String,
    pub model: String,
    pub api_key: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TestLlmRequest {
    pub api_base_url: Option<String>,
    pub model: Option<String>,
    pub api_key: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TestLlmResponse {
    pub success: bool,
    pub message: String,
    pub content_type: Option<String>,
    pub summary: Option<String>,
}

#[derive(Debug, Serialize, ToSchema, sqlx::FromRow)]
pub struct AdminEventItem {
    pub id: Uuid,
    pub content_type: String,
    pub title: String,
    pub province: Option<String>,
    pub city: Option<String>,
    pub summary: Option<String>,
    pub source_id: Option<Uuid>,
    pub source_name: String,
    pub source_url: String,
    pub exam_level: Option<String>,
    pub is_expired: bool,
    pub review_status: String,
    pub confidence: f32,
    pub tags: Vec<String>,
    pub published_at: Option<DateTime<Utc>>,
    pub fetched_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
