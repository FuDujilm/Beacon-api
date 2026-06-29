use crate::{app::AppState, error::ApiError};
use quick_xml::events::Event;
use quick_xml::Reader;
use reqwest::Client;
use std::collections::HashMap;

use super::models::{CallsignLookupResult, CallsignProfile, DxccInfo, QrzLookupRequest};

const QRZ_API_URL: &str = "https://xmldata.qrz.com/xml/current/";

pub fn lookup_exchange_callsign(callsign: &str) -> Result<CallsignLookupResult, ApiError> {
    validate_callsign(callsign)?;
    // Placeholder for the beacon-api callsign exchange database.
    // The public contract is in place; data persistence can be added without
    // changing the Flutter client.
    Ok(CallsignLookupResult::empty())
}

pub async fn lookup_qrz(
    state: &AppState,
    request: QrzLookupRequest,
) -> Result<CallsignLookupResult, ApiError> {
    let username = request.username.trim();
    let password = request.password.trim();
    let callsign = validate_callsign(&request.callsign)?;
    if username.is_empty() || password.is_empty() {
        return Err(ApiError::BadRequest(
            "请配置 QRZ.COM 用户名和密码".to_string(),
        ));
    }

    let client = Client::builder()
        .timeout(state.config.crawler_timeout)
        .user_agent("beacon-api/0.1")
        .build()
        .map_err(|e| ApiError::Crawl(e.to_string()))?;
    let session_key = login_qrz(&client, username, password).await?;
    let mut profile = fetch_qrz_callsign(&client, &session_key, &callsign).await?;
    if let Some(dxcc) = profile.dxcc.as_ref().and_then(|info| info.dxcc.clone()) {
        if let Ok(dxcc_info) = fetch_qrz_dxcc(&client, &session_key, &dxcc).await {
            profile.dxcc = Some(dxcc_info);
        }
    }
    if let Ok(html) = fetch_qrz_biography_html(&client, &session_key, &callsign).await {
        if !html.trim().is_empty() {
            profile.biography_html = Some(html);
        }
    }
    Ok(CallsignLookupResult {
        items: vec![profile],
    })
}

async fn login_qrz(client: &Client, username: &str, password: &str) -> Result<String, ApiError> {
    let xml = client
        .get(qrz_url(&[("username", username), ("password", password)]))
        .send()
        .await
        .map_err(|e| ApiError::Crawl(e.to_string()))?
        .error_for_status()
        .map_err(|e| ApiError::Crawl(e.to_string()))?
        .text()
        .await
        .map_err(|e| ApiError::Crawl(e.to_string()))?;
    let parsed = parse_qrz_xml(&xml)?;
    if let Some(error) = parsed
        .session
        .get("Error")
        .filter(|value| !value.is_empty())
    {
        return Err(ApiError::BadRequest(format!("QRZ 登录失败：{}", error)));
    }
    parsed
        .session
        .get("Key")
        .filter(|value| !value.is_empty())
        .cloned()
        .ok_or_else(|| ApiError::BadRequest("QRZ 未返回 session key".to_string()))
}

async fn fetch_qrz_callsign(
    client: &Client,
    session_key: &str,
    callsign: &str,
) -> Result<CallsignProfile, ApiError> {
    let xml = client
        .get(qrz_url(&[("s", session_key), ("callsign", callsign)]))
        .send()
        .await
        .map_err(|e| ApiError::Crawl(e.to_string()))?
        .error_for_status()
        .map_err(|e| ApiError::Crawl(e.to_string()))?
        .text()
        .await
        .map_err(|e| ApiError::Crawl(e.to_string()))?;
    let parsed = parse_qrz_xml(&xml)?;
    if let Some(error) = parsed
        .session
        .get("Error")
        .filter(|value| !value.is_empty())
    {
        return Err(ApiError::BadRequest(format!("QRZ 查询失败：{}", error)));
    }
    if parsed.callsign.is_empty() {
        return Err(ApiError::NotFound("QRZ 未返回该呼号资料".to_string()));
    }
    Ok(qrz_profile_from_fields(parsed.callsign))
}

async fn fetch_qrz_dxcc(
    client: &Client,
    session_key: &str,
    dxcc: &str,
) -> Result<DxccInfo, ApiError> {
    let xml = client
        .get(qrz_url(&[("s", session_key), ("dxcc", dxcc)]))
        .send()
        .await
        .map_err(|e| ApiError::Crawl(e.to_string()))?
        .error_for_status()
        .map_err(|e| ApiError::Crawl(e.to_string()))?
        .text()
        .await
        .map_err(|e| ApiError::Crawl(e.to_string()))?;
    let parsed = parse_qrz_xml(&xml)?;
    if let Some(error) = parsed
        .session
        .get("Error")
        .filter(|value| !value.is_empty())
    {
        return Err(ApiError::BadRequest(format!(
            "QRZ DXCC 查询失败：{}",
            error
        )));
    }
    if parsed.dxcc.is_empty() {
        return Err(ApiError::NotFound("QRZ 未返回 DXCC 资料".to_string()));
    }
    Ok(dxcc_info_from_fields(parsed.dxcc))
}

async fn fetch_qrz_biography_html(
    client: &Client,
    session_key: &str,
    callsign: &str,
) -> Result<String, ApiError> {
    let payload = client
        .get(qrz_url(&[("s", session_key), ("html", callsign)]))
        .send()
        .await
        .map_err(|e| ApiError::Crawl(e.to_string()))?
        .error_for_status()
        .map_err(|e| ApiError::Crawl(e.to_string()))?
        .text()
        .await
        .map_err(|e| ApiError::Crawl(e.to_string()))?;
    extract_biography_html(&payload)
}

fn extract_biography_html(payload: &str) -> Result<String, ApiError> {
    let trimmed = payload.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    let lower = trimmed.to_lowercase();
    if let Some(index) = lower.find("<!doctype html") {
        return Ok(trimmed[index..].trim().to_string());
    }
    if let Some(index) = lower.find("<html") {
        return Ok(trimmed[index..].trim().to_string());
    }
    if trimmed.contains("<QRZDatabase") {
        if let Some(error) = extract_xml_tag(trimmed, "Error") {
            return Err(ApiError::BadRequest(format!(
                "QRZ Biography 查询失败：{}",
                error
            )));
        }
        return Ok(String::new());
    }
    Ok(trimmed.to_string())
}

fn extract_xml_tag(payload: &str, tag: &str) -> Option<String> {
    let open = format!("<{}>", tag);
    let close = format!("</{}>", tag);
    let start = payload.find(&open)? + open.len();
    let end = payload[start..].find(&close)? + start;
    Some(payload[start..end].trim().to_string()).filter(|value| !value.is_empty())
}

fn qrz_profile_from_fields(fields: HashMap<String, String>) -> CallsignProfile {
    let callsign = value(&fields, "call").unwrap_or_default().to_uppercase();
    let first_name = value(&fields, "fname");
    let last_name = value(&fields, "name");
    let display_name = [first_name.as_deref(), last_name.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string();
    let address = [
        value(&fields, "addr1"),
        value(&fields, "addr2"),
        value(&fields, "state"),
        value(&fields, "zip"),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ");

    CallsignProfile {
        source: "qrz".to_string(),
        callsign,
        display_name: (!display_name.is_empty()).then_some(display_name),
        first_name,
        last_name,
        nickname: value(&fields, "nickname"),
        country: value(&fields, "country"),
        address: (!address.is_empty()).then_some(address),
        grid: value(&fields, "grid"),
        latitude: value(&fields, "lat").and_then(|value| value.parse().ok()),
        longitude: value(&fields, "lon").and_then(|value| value.parse().ok()),
        email: value(&fields, "email"),
        url: value(&fields, "url"),
        image_url: value(&fields, "image"),
        qsl: value(&fields, "qslmgr"),
        cq_zone: value(&fields, "cqzone"),
        itu_zone: value(&fields, "ituzone"),
        dxcc: value(&fields, "dxcc").map(|dxcc| DxccInfo {
            dxcc: Some(dxcc),
            ..Default::default()
        }),
        biography_html: value(&fields, "bio"),
        raw_updated_at: value(&fields, "moddate"),
    }
}

fn dxcc_info_from_fields(fields: HashMap<String, String>) -> DxccInfo {
    DxccInfo {
        dxcc: value(&fields, "dxcc"),
        name: value(&fields, "name"),
        continent: value(&fields, "continent").or_else(|| value(&fields, "cont")),
        country_code: value(&fields, "cc"),
        latitude: value(&fields, "lat").and_then(|value| value.parse().ok()),
        longitude: value(&fields, "lon").and_then(|value| value.parse().ok()),
        timezone: value(&fields, "timezone").or_else(|| value(&fields, "tz")),
        cq_zone: value(&fields, "cqzone"),
        itu_zone: value(&fields, "ituzone"),
        notes: value(&fields, "notes"),
    }
}

fn value(fields: &HashMap<String, String>, key: &str) -> Option<String> {
    fields
        .get(key)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn qrz_url(params: &[(&str, &str)]) -> String {
    let query = params
        .iter()
        .map(|(key, value)| format!("{}={}", key, urlencoding::encode(value)))
        .collect::<Vec<_>>()
        .join(";");
    format!("{}?{}", QRZ_API_URL, query)
}

fn validate_callsign(callsign: &str) -> Result<String, ApiError> {
    let normalized = callsign.trim().to_uppercase();
    if normalized.len() < 3 || normalized.len() > 16 {
        return Err(ApiError::BadRequest("请输入有效呼号".to_string()));
    }
    if !normalized
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '/' || ch == '-')
    {
        return Err(ApiError::BadRequest("呼号包含非法字符".to_string()));
    }
    Ok(normalized)
}

#[derive(Default)]
struct QrzXml {
    session: HashMap<String, String>,
    callsign: HashMap<String, String>,
    dxcc: HashMap<String, String>,
    html: HashMap<String, String>,
}

fn parse_qrz_xml(xml: &str) -> Result<QrzXml, ApiError> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut result = QrzXml::default();
    let mut section: Option<String> = None;
    let mut field: Option<String> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => {
                let name = String::from_utf8_lossy(event.name().as_ref()).to_string();
                match name.as_str() {
                    "Session" | "Callsign" | "DXCC" | "HTML" | "html" | "Bio" | "bio" => {
                        section = Some(name.clone());
                        if matches!(name.as_str(), "HTML" | "html" | "Bio" | "bio") {
                            field = Some(name);
                        }
                    }
                    _ => field = Some(name),
                }
            }
            Ok(Event::Text(text)) => {
                if let (Some(section), Some(field)) = (section.as_deref(), field.as_deref()) {
                    let value = text
                        .decode()
                        .map_err(|e| ApiError::Crawl(e.to_string()))?
                        .trim()
                        .to_string();
                    if !value.is_empty() {
                        match section {
                            "Session" => {
                                result.session.insert(field.to_string(), value);
                            }
                            "Callsign" => {
                                result.callsign.insert(field.to_string(), value);
                            }
                            "DXCC" => {
                                result.dxcc.insert(field.to_string(), value);
                            }
                            "HTML" | "html" | "Bio" | "bio" => {
                                result.html.insert(field.to_string(), value);
                            }
                            _ => {}
                        }
                    }
                }
            }
            Ok(Event::End(event)) => {
                let name = String::from_utf8_lossy(event.name().as_ref()).to_string();
                match name.as_str() {
                    "Session" | "Callsign" | "DXCC" | "HTML" | "html" | "Bio" | "bio" => {
                        section = None;
                        field = None;
                    }
                    _ => field = None,
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(ApiError::Crawl(format!("QRZ XML 解析失败：{}", e))),
            _ => {}
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_qrz_callsign_xml() {
        let xml = r#"
        <QRZDatabase>
          <Callsign>
            <call>BA1ABC</call>
            <fname>San</fname>
            <name>Zhang</name>
            <grid>OM89dw</grid>
            <lat>39.9</lat>
            <lon>116.4</lon>
            <country>China</country>
          </Callsign>
          <Session><Key>abc</Key></Session>
        </QRZDatabase>"#;

        let parsed = parse_qrz_xml(xml).unwrap();
        let profile = qrz_profile_from_fields(parsed.callsign);
        assert_eq!(profile.callsign, "BA1ABC");
        assert_eq!(profile.display_name.as_deref(), Some("San Zhang"));
        assert_eq!(profile.grid.as_deref(), Some("OM89dw"));
        assert_eq!(profile.latitude, Some(39.9));
    }

    #[test]
    fn parses_qrz_error() {
        let xml = r#"
        <QRZDatabase>
          <Session><Error>Session Timeout</Error></Session>
        </QRZDatabase>"#;

        let parsed = parse_qrz_xml(xml).unwrap();
        assert_eq!(
            parsed.session.get("Error").map(String::as_str),
            Some("Session Timeout")
        );
    }

    #[test]
    fn parses_qrz_dxcc_xml() {
        let xml = r#"
        <QRZDatabase>
          <DXCC>
            <dxcc>318</dxcc>
            <name>China</name>
            <continent>AS</continent>
            <cqzone>24</cqzone>
            <ituzone>44</ituzone>
            <lat>35.0</lat>
            <lon>103.0</lon>
          </DXCC>
          <Session><Key>abc</Key></Session>
        </QRZDatabase>"#;

        let parsed = parse_qrz_xml(xml).unwrap();
        let dxcc = dxcc_info_from_fields(parsed.dxcc);
        assert_eq!(dxcc.dxcc.as_deref(), Some("318"));
        assert_eq!(dxcc.name.as_deref(), Some("China"));
        assert_eq!(dxcc.continent.as_deref(), Some("AS"));
        assert_eq!(dxcc.cq_zone.as_deref(), Some("24"));
    }

    #[test]
    fn extracts_biography_from_mixed_qrz_response() {
        let payload = r#"<?xml version="1.0" encoding="utf-8" ?>
<QRZDatabase version="1.36" xmlns="http://xmldata.qrz.com">
<!DOCTYPE html>
<html><body><div id="biodata">Meow</div></body></html>"#;

        let html = extract_biography_html(payload).unwrap();
        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.contains("Meow"));
    }
}
