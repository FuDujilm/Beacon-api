use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, IntoParams)]
pub struct FrequencyAllocationQuery {
    pub region: Option<String>,
    pub service: Option<String>,
    pub q: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema, Clone)]
pub struct FrequencyAllocationItem {
    #[serde(default = "default_region")]
    pub region: String,
    pub lower_mhz: f64,
    pub upper_mhz: f64,
    pub unit: String,
    pub services: Vec<String>,
    pub footnotes: Vec<String>,
    pub source: String,
    pub sort_order: i64,
}

fn default_region() -> String {
    "CN".to_string()
}
