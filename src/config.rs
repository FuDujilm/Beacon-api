use anyhow::Context;
use std::{env, time::Duration};

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub server_addr: String,
    pub oauth_base_url: String,
    pub oauth_client_id: Option<String>,
    pub oauth_client_secret: Option<String>,
    pub oauth_redirect_uri: Option<String>,
    pub admin_min_security_level: i32,
    pub crawler_timeout: Duration,
    pub crawler_max_bytes: usize,
    pub llm_api_base_url: String,
    pub llm_api_key: Option<String>,
    pub llm_model: String,
    pub satellite_sync_enabled: bool,
    pub satellite_sync_interval: Duration,
    pub satellite_active_frequencies_url: String,
    pub satellite_all_frequencies_url: String,
    pub satellite_satnogs_url: String,
    pub satellite_amsat_catalog_url: String,
    pub satellite_amsat_summary_url: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            database_url: env::var("DATABASE_URL").context("DATABASE_URL 未配置")?,
            server_addr: env::var("SERVER_ADDR").unwrap_or_else(|_| "0.0.0.0:3002".to_string()),
            oauth_base_url: env::var("OAUTH_BASE_URL")
                .unwrap_or_else(|_| "https://oauth.mzyd.work".to_string())
                .trim_end_matches('/')
                .to_string(),
            oauth_client_id: env::var("OAUTH_CLIENT_ID").ok().filter(|v| !v.is_empty()),
            oauth_client_secret: env::var("OAUTH_CLIENT_SECRET")
                .ok()
                .filter(|v| !v.is_empty()),
            oauth_redirect_uri: env::var("OAUTH_REDIRECT_URI")
                .ok()
                .filter(|v| !v.is_empty()),
            admin_min_security_level: env::var("ADMIN_MIN_SECURITY_LEVEL")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3),
            crawler_timeout: Duration::from_secs(
                env::var("CRAWLER_TIMEOUT_SECONDS")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(12),
            ),
            crawler_max_bytes: env::var("CRAWLER_MAX_BYTES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(2 * 1024 * 1024),
            llm_api_base_url: env::var("LLM_API_BASE_URL")
                .unwrap_or_else(|_| "https://api.openai.com/v1".to_string()),
            llm_api_key: env::var("LLM_API_KEY").ok().filter(|v| !v.is_empty()),
            llm_model: env::var("LLM_MODEL").unwrap_or_else(|_| "gpt-4.1-mini".to_string()),
            satellite_sync_enabled: env::var("SATELLITE_SYNC_ENABLED")
                .ok()
                .map(|v| !matches!(v.as_str(), "0" | "false" | "FALSE" | "off" | "OFF"))
                .unwrap_or(true),
            satellite_sync_interval: Duration::from_secs(
                env::var("SATELLITE_SYNC_INTERVAL_SECONDS")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(6 * 60 * 60),
            ),
            satellite_active_frequencies_url: env::var("SATELLITE_ACTIVE_FREQUENCIES_URL")
                .unwrap_or_else(|_| {
                    "https://raw.githubusercontent.com/palewire/ham-satellite-database/main/data/amsat-active-frequencies.json".to_string()
                }),
            satellite_all_frequencies_url: env::var("SATELLITE_ALL_FREQUENCIES_URL")
                .unwrap_or_else(|_| {
                    "https://raw.githubusercontent.com/palewire/ham-satellite-database/main/data/amsat-all-frequencies.json".to_string()
                }),
            satellite_satnogs_url: env::var("SATELLITE_SATNOGS_URL").unwrap_or_else(|_| {
                "https://raw.githubusercontent.com/palewire/ham-satellite-database/main/data/satnogs.json".to_string()
            }),
            satellite_amsat_catalog_url: env::var("SATELLITE_AMSAT_CATALOG_URL")
                .unwrap_or_else(|_| {
                    "https://www.amsat.org/status/api/v1/catalog.php?include_stats=true".to_string()
                }),
            satellite_amsat_summary_url: env::var("SATELLITE_AMSAT_SUMMARY_URL")
                .unwrap_or_else(|_| {
                    "https://www.amsat.org/status/api/v1/summary.php?hours=24".to_string()
                }),
        })
    }
}
