use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{ApiError, ApiResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FetchedDocument {
    pub url: String,
    pub content_type: Option<String>,
    pub body: String,
}

pub async fn fetch_source(
    client: &reqwest::Client,
    url: &str,
    parser_config: &Value,
    max_bytes: usize,
) -> ApiResult<FetchedDocument> {
    let max_bytes = parser_config
        .get("max_bytes")
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or(max_bytes);
    let method = parser_config
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or("GET")
        .to_ascii_uppercase();

    let mut request = match method.as_str() {
        "POST" => client.post(url),
        "GET" => client.get(url),
        other => {
            return Err(ApiError::BadRequest(format!(
                "不支持的来源请求方法：{other}"
            )))
        }
    };

    if let Some(headers) = parser_config.get("headers").and_then(Value::as_object) {
        for (name, value) in headers {
            if let Some(value) = value.as_str() {
                request = request.header(name, value);
            }
        }
    }

    if method == "POST" {
        if let Some(body) = parser_config.get("body") {
            request = request.json(body);
        }
    }

    tracing::info!(url, method = %method, "fetch source request started");

    let response = request.send().await.map_err(|err| {
        let reason = if err.is_timeout() {
            "timeout"
        } else if err.is_connect() {
            "connect"
        } else if err.is_request() {
            "request"
        } else {
            "unknown"
        };
        ApiError::Crawl(format!("{reason} error while requesting {url}: {err}"))
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(ApiError::Crawl(format!("{url} returned HTTP {status}")));
    }

    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(ToOwned::to_owned);
    let bytes = response.bytes().await.map_err(|err| {
        ApiError::Crawl(format!("failed reading response body from {url}: {err}"))
    })?;
    if bytes.len() > max_bytes {
        return Err(ApiError::Crawl(format!(
            "{url} response exceeds max size: {} bytes",
            bytes.len()
        )));
    }

    let body = String::from_utf8_lossy(&bytes).to_string();
    tracing::info!(
        url,
        method = %method,
        bytes = body.len(),
        content_type = ?content_type,
        "fetch source request completed"
    );
    Ok(FetchedDocument {
        url: url.to_string(),
        content_type,
        body,
    })
}
