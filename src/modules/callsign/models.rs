use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct QrzLookupRequest {
    pub username: String,
    pub password: String,
    pub callsign: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone, Default)]
pub struct CallsignProfile {
    pub source: String,
    pub callsign: String,
    pub display_name: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub nickname: Option<String>,
    pub country: Option<String>,
    pub address: Option<String>,
    pub grid: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub email: Option<String>,
    pub url: Option<String>,
    pub image_url: Option<String>,
    pub qsl: Option<String>,
    pub cq_zone: Option<String>,
    pub itu_zone: Option<String>,
    pub dxcc: Option<DxccInfo>,
    pub biography_html: Option<String>,
    pub raw_updated_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone, Default)]
pub struct DxccInfo {
    pub dxcc: Option<String>,
    pub name: Option<String>,
    pub continent: Option<String>,
    pub country_code: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub timezone: Option<String>,
    pub cq_zone: Option<String>,
    pub itu_zone: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct CallsignLookupResult {
    pub items: Vec<CallsignProfile>,
}

impl CallsignLookupResult {
    pub fn empty() -> Self {
        Self { items: Vec::new() }
    }
}
