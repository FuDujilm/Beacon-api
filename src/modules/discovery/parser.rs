use base64::{engine::general_purpose::STANDARD, Engine as _};
use chrono::{DateTime, FixedOffset, NaiveDateTime, TimeZone, Utc};
use scraper::{Html, Selector};
use serde_json::{json, Value};

use super::llm::LlmArticleExtraction;

#[derive(Debug)]
pub struct ParsedEvent {
    pub external_source: String,
    pub external_id: String,
    pub dedup_key: String,
    pub title: String,
    pub province: Option<String>,
    pub city: Option<String>,
    pub content_type: String,
    pub exam_level: Option<String>,
    pub status: String,
    pub registration_start: Option<DateTime<Utc>>,
    pub registration_end: Option<DateTime<Utc>>,
    pub exam_time: Option<DateTime<Utc>>,
    pub venue: Option<String>,
    pub signup_url: Option<String>,
    pub source_url: String,
    pub summary: Option<String>,
    pub published_at: Option<DateTime<Utc>>,
    pub tags: Vec<String>,
    pub confidence: f32,
    pub llm_model: Option<String>,
    pub llm_raw_output: Option<Value>,
}

pub fn parse_crac_zhipu_advice(
    body: &str,
    detail_url_template: Option<&str>,
) -> anyhow::Result<Vec<ParsedEvent>> {
    let value: Value = serde_json::from_str(body)?;
    let Some(list) = value
        .get("res")
        .and_then(|res| res.get("list"))
        .and_then(Value::as_array)
    else {
        return Ok(Vec::new());
    };

    let mut events = Vec::new();
    for item in list {
        let Some(title) = item.get("name").and_then(Value::as_str) else {
            continue;
        };

        let id = item.get("id").and_then(Value::as_str).unwrap_or_default();
        let content = item
            .get("content")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let source_url = detail_url_template
            .map(|template| build_detail_url(template, id, "0"))
            .unwrap_or_else(|| id.to_string());
        let clean_text = html_to_text(content);
        let summary = truncate_summary(&clean_text, 180);

        let province = infer_province(title).or_else(|| infer_province(&clean_text));
        let exam_level = infer_exam_level(title).or_else(|| infer_exam_level(&clean_text));
        events.push(ParsedEvent {
            external_source: "crac_zhipu_exam_advice_api".to_string(),
            external_id: id.to_string(),
            dedup_key: build_dedup_key(
                "crac_zhipu_exam_advice_api",
                "exam_info",
                title,
                province.as_deref(),
            ),
            title: title.trim().to_string(),
            province,
            city: None,
            content_type: "exam_info".to_string(),
            exam_level,
            status: "unknown".to_string(),
            registration_start: None,
            registration_end: None,
            exam_time: None,
            venue: None,
            signup_url: None,
            source_url,
            summary,
            published_at: parse_datetime(item.get("createDate").and_then(Value::as_str)),
            tags: vec!["考试资讯".to_string()],
            confidence: 0.95,
            llm_model: None,
            llm_raw_output: None,
        });
    }

    Ok(events)
}

pub fn parse_crac_zhipu_exam_list(
    body: &str,
    detail_url_template: Option<&str>,
) -> anyhow::Result<Vec<ParsedEvent>> {
    let value: Value = serde_json::from_str(body)?;
    let Some(list) = value
        .get("res")
        .and_then(|res| res.get("list"))
        .and_then(Value::as_array)
    else {
        return Ok(Vec::new());
    };

    let mut events = Vec::new();
    for item in list {
        let id = item
            .get("examId")
            .or_else(|| item.get("id"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        if id.is_empty() {
            continue;
        }

        let title = item
            .get("adviceName")
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .unwrap_or("CRAC 考试安排");
        let province = nested_name(item, "province");
        let city = nested_name(item, "city");
        let exam_level = item
            .get("type")
            .and_then(Value::as_str)
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        let venue = item
            .get("examArea")
            .or_else(|| item.get("area"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned);
        let registration_start =
            parse_datetime_flexible(item.get("signUpStartDate").and_then(Value::as_str));
        let registration_end =
            parse_datetime_flexible(item.get("signUpEndDate").and_then(Value::as_str));
        let exam_time = parse_datetime_flexible(item.get("examDate").and_then(Value::as_str));
        let mode = item.get("mode").and_then(Value::as_str).map(exam_mode);
        let max_num = item.get("maxNum").and_then(Value::as_i64);
        let telephone = item
            .get("telephone")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let organizer = item
            .get("organizer")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let email = item
            .get("email")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let remarks = item
            .get("remarks")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let advice_id = item
            .get("adviceId")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let source_url = detail_url_template
            .filter(|_| !advice_id.is_empty())
            .map(|template| build_detail_url(template, advice_id, "0"))
            .unwrap_or_else(|| format!("crac://exam/{id}"));
        let summary = build_crac_exam_summary(CracExamSummary {
            organizer,
            registration_start: item.get("signUpStartDate").and_then(Value::as_str),
            registration_end: item.get("signUpEndDate").and_then(Value::as_str),
            supplement_end: item.get("supplementEndDate").and_then(Value::as_str),
            exam_date: item.get("examDate").and_then(Value::as_str),
            max_num,
            telephone,
            mode,
            exam_level: exam_level.as_deref(),
            venue: venue.as_deref(),
            email,
            remarks,
        });

        events.push(ParsedEvent {
            external_source: "crac_zhipu_exam_list_api".to_string(),
            external_id: id.to_string(),
            dedup_key: build_dedup_key(
                "crac_zhipu_exam_list_api",
                "exam_info",
                &format!("{}|{}", title, exam_level.as_deref().unwrap_or_default()),
                province.as_deref(),
            ),
            title: title.trim().to_string(),
            province,
            city,
            content_type: "exam_info".to_string(),
            exam_level,
            status: crac_exam_status(item.get("state").and_then(Value::as_str)).to_string(),
            registration_start,
            registration_end,
            exam_time,
            venue,
            signup_url: Some(
                "https://zhipu.allspectrum.cn:9528/CRAC/crac/pages/stu_choose.html".to_string(),
            ),
            source_url,
            summary,
            published_at: parse_datetime_flexible(item.get("createDate").and_then(Value::as_str)),
            tags: vec!["考试资讯".to_string(), "CRAC".to_string()],
            confidence: 0.99,
            llm_model: None,
            llm_raw_output: None,
        });
    }

    Ok(events)
}

pub fn parse_sichuan_exam_api(body: &str, source_url: &str) -> anyhow::Result<Vec<ParsedEvent>> {
    let value: Value = serde_json::from_str(body)?;
    let Some(list) = value.get("datas").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };

    let mut events = Vec::new();
    for item in list {
        let Some(title) = item.get("projName").and_then(Value::as_str) else {
            continue;
        };

        let id = item
            .get("projId")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if id.is_empty() {
            continue;
        }

        let remark = item
            .get("remark")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let signup_start = item
            .get("signupStartTime")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let signup_end = item
            .get("signupEndTime")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let summary = build_sichuan_summary(signup_start, signup_end, remark);
        let city = item
            .get("examCity")
            .and_then(Value::as_str)
            .map(normalize_city)
            .filter(|value| !value.is_empty());
        let status = item
            .get("projStatus")
            .and_then(Value::as_i64)
            .map(sichuan_status)
            .unwrap_or("unknown")
            .to_string();
        let exam_level = infer_exam_level(title).or_else(|| infer_exam_level(remark));

        events.push(ParsedEvent {
            external_source: "sichuan_exam_api".to_string(),
            external_id: id.to_string(),
            dedup_key: build_dedup_key("sichuan_exam_api", "exam_info", title, Some("四川省")),
            title: title.trim().to_string(),
            province: Some("四川省".to_string()),
            city,
            content_type: "exam_info".to_string(),
            exam_level,
            status,
            registration_start: parse_date(signup_start),
            registration_end: parse_date(signup_end),
            exam_time: parse_first_chinese_datetime(remark),
            venue: None,
            signup_url: Some(source_url.to_string()),
            source_url: format!("{source_url}#projId={id}"),
            summary,
            published_at: parse_date(signup_start),
            tags: vec!["考试资讯".to_string(), "四川省".to_string()],
            confidence: 0.98,
            llm_model: None,
            llm_raw_output: None,
        });
    }

    Ok(events)
}

#[derive(Debug, Clone)]
pub struct ChongqingArticle {
    pub id: String,
    pub title: String,
    pub href: String,
    pub release_date: Option<String>,
    pub content_text: String,
    pub content_hash: String,
}

pub fn extract_chongqing_articles(body: &str) -> anyhow::Result<Vec<ChongqingArticle>> {
    let Some(table_json) = extract_js_array(body, "tableData") else {
        return Ok(Vec::new());
    };
    let list: Vec<Value> = serde_json::from_str(&table_json)?;
    let mut articles = Vec::new();
    for item in list {
        let id = item.get("id").and_then(Value::as_str).unwrap_or_default();
        let title = item
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if id.is_empty() || title.is_empty() {
            continue;
        }
        let href = item.get("href").and_then(Value::as_str).unwrap_or_default();
        let content_html = item
            .get("content")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        articles.push(ChongqingArticle {
            id: id.to_string(),
            title: title.trim().to_string(),
            href: href.to_string(),
            release_date: item
                .get("releaseDate")
                .or_else(|| item.get("updateDate"))
                .or_else(|| item.get("createDate"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned),
            content_hash: sha256_hex(&format!("{title}\n{content_html}")),
            content_text: html_to_text(&content_html),
        });
    }
    Ok(articles)
}

pub fn build_chongqing_event(
    article: &ChongqingArticle,
    source_url: &str,
    extraction: Option<LlmArticleExtraction>,
) -> ParsedEvent {
    let fallback = fallback_extract_article(&article.title, &article.content_text);
    let mut extraction = extraction.unwrap_or(fallback);
    let content_type = normalize_content_type(&extraction.content_type);
    let source_url = build_absolute_url(source_url, &article.href);
    let tags = if extraction.tags.is_empty() {
        vec!["重庆市".to_string()]
    } else {
        extraction.tags
    };
    attach_article_source_hash(
        &mut extraction.standard_json,
        &article.title,
        &source_url,
        article.release_date.as_deref(),
        &article.content_hash,
    );
    let llm_raw_output = Some(json!({
        "schema": "beacon.discovery.llm_extraction.v1",
        "standard": extraction.standard_json,
        "provider": extraction.raw_output
    }));

    ParsedEvent {
        external_source: "chongqing_notice_table_data".to_string(),
        external_id: article.id.clone(),
        dedup_key: build_dedup_key(
            "chongqing_notice_table_data",
            &content_type,
            &article.title,
            Some("重庆市"),
        ),
        title: article.title.clone(),
        province: Some("重庆市".to_string()),
        city: Some("重庆市".to_string()),
        content_type,
        exam_level: extraction.exam_level,
        status: extraction.status.unwrap_or_else(|| "unknown".to_string()),
        registration_start: parse_datetime_flexible(extraction.registration_start.as_deref()),
        registration_end: parse_datetime_flexible(extraction.registration_end.as_deref()),
        exam_time: parse_datetime_flexible(extraction.exam_time.as_deref()),
        venue: extraction.venue,
        signup_url: Some(source_url.clone()),
        source_url,
        summary: extraction
            .summary
            .or_else(|| truncate_summary(&article.content_text, 220)),
        published_at: article
            .release_date
            .as_deref()
            .and_then(parse_date_optional),
        tags,
        confidence: extraction.confidence,
        llm_model: extraction.model,
        llm_raw_output,
    }
}

fn attach_article_source_hash(
    standard_json: &mut Value,
    title: &str,
    source_url: &str,
    published_at: Option<&str>,
    content_hash: &str,
) {
    if !standard_json.is_object() {
        *standard_json = json!({});
    }
    let Some(root) = standard_json.as_object_mut() else {
        return;
    };
    let source = root.entry("source").or_insert_with(|| json!({}));
    if !source.is_object() {
        *source = json!({});
    }
    let Some(source) = source.as_object_mut() else {
        return;
    };
    source.entry("title").or_insert_with(|| json!(title));
    source
        .entry("source_name")
        .or_insert_with(|| json!("重庆市业余无线电通知公告"));
    source
        .entry("source_url")
        .or_insert_with(|| json!(source_url));
    source
        .entry("published_at")
        .or_insert_with(|| published_at.map_or(Value::Null, |value| json!(value)));
    source.insert("content_hash".to_string(), json!(content_hash));
}

fn fallback_extract_article(title: &str, content_text: &str) -> LlmArticleExtraction {
    let content_type = if title.contains("换发") || title.contains("证书") {
        "license_renewal"
    } else if title.contains("考试") || title.contains("验证") || content_text.contains("考试")
    {
        "exam_info"
    } else if title.contains("题库") {
        "exam_info"
    } else {
        "other"
    };
    let exam_level = infer_exam_level(title).or_else(|| infer_exam_level(content_text));
    let summary = truncate_summary(content_text, 220);
    let standard_json = json!({
        "classification": {
            "content_type": content_type,
            "summary": summary,
            "tags": ["重庆市"],
            "confidence": 0.62
        },
        "location": {
            "province": "重庆市",
            "city": "重庆市"
        },
        "exam": {
            "is_exam": content_type == "exam_info",
            "level": exam_level,
            "status": "unknown",
            "registration_start": null,
            "registration_end": null,
            "exam_time": null,
            "venue": null,
            "signup_url": null
        },
        "license_renewal": {
            "is_license_renewal": content_type == "license_renewal",
            "batch": null,
            "deadline": null
        },
        "source": {
            "title": title,
            "source_name": "重庆市业余无线电通知公告",
            "source_url": null,
            "published_at": null,
            "content_hash": null
        },
        "quality": {
            "needs_review": true,
            "reasons": ["fallback_rule_extraction"]
        }
    });
    LlmArticleExtraction {
        content_type: content_type.to_string(),
        summary,
        exam_level,
        status: Some("unknown".to_string()),
        registration_start: None,
        registration_end: None,
        exam_time: None,
        venue: None,
        tags: vec!["重庆市".to_string()],
        confidence: 0.62,
        standard_json,
        raw_output: Some(json!({"fallback": true, "reason": "LLM_API_KEY 未配置或未返回结果"})),
        model: None,
    }
}

pub fn extraction_from_standard_json(
    standard_json: Value,
    model: Option<String>,
) -> LlmArticleExtraction {
    let classification = standard_json
        .get("classification")
        .unwrap_or(&Value::Null)
        .clone();
    let exam = standard_json.get("exam").unwrap_or(&Value::Null).clone();
    LlmArticleExtraction {
        content_type: classification
            .get("content_type")
            .and_then(Value::as_str)
            .unwrap_or("other")
            .to_string(),
        summary: classification
            .get("summary")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned),
        exam_level: exam
            .get("level")
            .or_else(|| exam.get("exam_level"))
            .and_then(Value::as_str)
            .map(ToOwned::to_owned),
        status: exam
            .get("status")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned),
        registration_start: exam
            .get("registration_start")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned),
        registration_end: exam
            .get("registration_end")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned),
        exam_time: exam
            .get("exam_time")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned),
        venue: exam
            .get("venue")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned),
        tags: classification
            .get("tags")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(ToOwned::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
        confidence: classification
            .get("confidence")
            .and_then(Value::as_f64)
            .unwrap_or(0.7) as f32,
        standard_json,
        raw_output: Some(json!({"reused": true, "reason": "content_hash unchanged"})),
        model,
    }
}

fn sha256_hex(value: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(value.as_bytes());
    format!("{digest:x}")
}

fn extract_js_array(body: &str, variable: &str) -> Option<String> {
    let marker = format!("var {variable} = ");
    let start = body.find(&marker)? + marker.len();
    let mut depth = 0_i32;
    let mut in_string = false;
    let mut escaped = false;
    for (offset, ch) in body[start..].char_indices() {
        let end = start + offset + ch.len_utf8();
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(body[start..end].to_string());
                }
            }
            _ => {}
        }
    }
    None
}

fn normalize_content_type(value: &str) -> String {
    match value {
        "exam_info" | "license_renewal" | "policy" | "activity" | "other" => value.to_string(),
        "exam_notice" => "exam_info".to_string(),
        _ => "other".to_string(),
    }
}

pub fn build_absolute_url(list_url: &str, href: &str) -> String {
    if href.starts_with("http://") || href.starts_with("https://") {
        return href.to_string();
    }
    let base = list_url
        .split_once("/wxdks/")
        .map(|(origin, _)| origin)
        .unwrap_or("https://wxdks.jjxxw.cq.gov.cn:8001");
    if href.starts_with('/') {
        format!("{base}{href}")
    } else {
        format!("{base}/{href}")
    }
}

struct CracExamSummary<'a> {
    organizer: &'a str,
    registration_start: Option<&'a str>,
    registration_end: Option<&'a str>,
    supplement_end: Option<&'a str>,
    exam_date: Option<&'a str>,
    max_num: Option<i64>,
    telephone: &'a str,
    mode: Option<&'a str>,
    exam_level: Option<&'a str>,
    venue: Option<&'a str>,
    email: &'a str,
    remarks: &'a str,
}

fn build_crac_exam_summary(input: CracExamSummary<'_>) -> Option<String> {
    let mut parts = Vec::new();
    push_labeled(&mut parts, "组织者", Some(input.organizer));
    push_labeled(&mut parts, "报名开始日期", input.registration_start);
    push_labeled(&mut parts, "报名截止日期", input.registration_end);
    push_labeled(&mut parts, "补充材料截止日期", input.supplement_end);
    push_labeled(&mut parts, "考试日期", input.exam_date);
    if let Some(max_num) = input.max_num {
        parts.push(format!("最多参考人数：{max_num}"));
    }
    push_labeled(&mut parts, "联系方式", Some(input.telephone));
    push_labeled(&mut parts, "考试方式", input.mode);
    push_labeled(&mut parts, "考试类型", input.exam_level);
    push_labeled(&mut parts, "考试地点", input.venue);
    push_labeled(&mut parts, "电子邮箱", Some(input.email));
    push_labeled(&mut parts, "备注", Some(input.remarks));
    truncate_summary(&parts.join("；"), 360)
}

fn push_labeled(parts: &mut Vec<String>, label: &str, value: Option<&str>) {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return;
    };
    parts.push(format!("{label}：{value}"));
}

fn nested_name(item: &Value, key: &str) -> Option<String> {
    item.get(key)
        .and_then(|value| value.get("name"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn exam_mode(value: &str) -> &'static str {
    match value {
        "0" => "机上考试",
        "1" => "纸质考试",
        _ => "未知",
    }
}

fn crac_exam_status(value: Option<&str>) -> &'static str {
    match value {
        Some("0") => "open",
        Some("1") => "scheduled",
        Some("2") => "closed",
        Some("3") => "finished",
        Some("4") => "cancelled",
        _ => "unknown",
    }
}

fn build_sichuan_summary(signup_start: &str, signup_end: &str, remark: &str) -> Option<String> {
    let remark = normalize_space(remark);
    let mut parts = Vec::new();
    if !signup_start.is_empty() || !signup_end.is_empty() {
        parts.push(format!("报名时间：{signup_start} 至 {signup_end}"));
    }
    if !remark.is_empty() {
        parts.push(remark);
    }
    truncate_summary(&parts.join("。"), 220)
}

fn normalize_city(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        return String::new();
    }
    if value.ends_with('市') {
        value.to_string()
    } else {
        format!("{value}市")
    }
}

fn sichuan_status(value: i64) -> &'static str {
    match value {
        1 => "open",
        2 => "scheduled",
        3 => "closed",
        4 => "finished",
        _ => "unknown",
    }
}

fn build_dedup_key(
    source: &str,
    content_type: &str,
    title: &str,
    province: Option<&str>,
) -> String {
    format!(
        "{}|{}|{}|{}",
        source,
        content_type,
        normalize_title(title),
        province.unwrap_or_default()
    )
}

fn normalize_title(value: &str) -> String {
    value
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect::<String>()
        .replace('，', ",")
        .replace('、', ",")
        .replace('（', "(")
        .replace('）', ")")
}

fn build_detail_url(template: &str, id: &str, content_type: &str) -> String {
    template
        .replace("{id}", &STANDARD.encode(id))
        .replace("{type}", &STANDARD.encode(content_type))
}

fn html_to_text(value: &str) -> String {
    let fragment = Html::parse_fragment(value);
    let selector = Selector::parse("body, p, div, span, td, th, li").expect("valid selector");
    let mut parts = Vec::new();
    for node in fragment.select(&selector) {
        let text = node.text().collect::<Vec<_>>().join("");
        let text = normalize_space(&text);
        if !text.is_empty() {
            parts.push(text);
        }
    }

    if parts.is_empty() {
        normalize_space(value)
    } else {
        normalize_space(&parts.join(" "))
    }
}

fn normalize_space(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn truncate_summary(value: &str, max_chars: usize) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }

    let mut summary = value.chars().take(max_chars).collect::<String>();
    if value.chars().count() > max_chars {
        summary.push_str("...");
    }
    Some(summary)
}

fn parse_datetime(value: Option<&str>) -> Option<DateTime<Utc>> {
    let value = value?;
    NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S")
        .ok()
        .and_then(local_datetime_to_utc)
}

fn parse_datetime_flexible(value: Option<&str>) -> Option<DateTime<Utc>> {
    let value = value?.trim();
    if value.is_empty() {
        return None;
    }

    for format in ["%Y-%m-%d %H:%M:%S", "%Y-%m-%d %H:%M"] {
        if let Ok(datetime) = NaiveDateTime::parse_from_str(value, format) {
            return local_datetime_to_utc(datetime);
        }
    }
    None
}

fn parse_date(value: &str) -> Option<DateTime<Utc>> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }

    NaiveDateTime::parse_from_str(&format!("{value} 00:00:00"), "%Y-%m-%d %H:%M:%S")
        .ok()
        .and_then(local_datetime_to_utc)
}

fn parse_date_optional(value: &str) -> Option<DateTime<Utc>> {
    parse_date(value)
}

fn parse_first_chinese_datetime(value: &str) -> Option<DateTime<Utc>> {
    let normalized = value
        .replace("年", "-")
        .replace("月", "-")
        .replace("日", "")
        .replace("（周六）", "")
        .replace("（周日）", "")
        .replace("（星期六）", "")
        .replace("（星期日）", "");

    for token in normalized.split(['。', '，', '；', ';', '、', '\n']) {
        let token = token.trim();
        let Some(start) = token.find(|ch: char| ch.is_ascii_digit()) else {
            continue;
        };
        let candidate = &token[start..];
        for format in ["%Y-%m-%d %H:%M", "%Y-%m-%d"] {
            if let Ok(datetime) = if format.ends_with("%d") {
                NaiveDateTime::parse_from_str(&format!("{candidate} 00:00"), "%Y-%m-%d %H:%M")
            } else {
                NaiveDateTime::parse_from_str(candidate, format)
            } {
                return local_datetime_to_utc(datetime);
            }
        }
    }
    None
}

fn local_datetime_to_utc(datetime: NaiveDateTime) -> Option<DateTime<Utc>> {
    let offset = FixedOffset::east_opt(8 * 3600)?;
    offset
        .from_local_datetime(&datetime)
        .single()
        .map(|datetime| datetime.with_timezone(&Utc))
}

fn infer_exam_level(value: &str) -> Option<String> {
    let mut levels = Vec::new();
    for level in ["A", "B", "C"] {
        if value.contains(&format!("{level}类")) || value.contains(&format!("{level}、")) {
            levels.push(level);
        }
    }
    if levels.is_empty() {
        None
    } else {
        Some(levels.join(","))
    }
}

fn infer_province(value: &str) -> Option<String> {
    const PROVINCES: [&str; 34] = [
        "北京市",
        "天津市",
        "河北省",
        "山西省",
        "内蒙古自治区",
        "辽宁省",
        "吉林省",
        "黑龙江省",
        "上海市",
        "江苏省",
        "浙江省",
        "安徽省",
        "福建省",
        "江西省",
        "山东省",
        "河南省",
        "湖北省",
        "湖南省",
        "广东省",
        "广西壮族自治区",
        "海南省",
        "重庆市",
        "四川省",
        "贵州省",
        "云南省",
        "西藏自治区",
        "陕西省",
        "甘肃省",
        "青海省",
        "宁夏回族自治区",
        "新疆维吾尔自治区",
        "香港特别行政区",
        "澳门特别行政区",
        "台湾省",
    ];

    for province in PROVINCES {
        if value.contains(province) {
            return Some(province.to_string());
        }
        let short = province
            .trim_end_matches("省")
            .trim_end_matches("市")
            .trim_end_matches("自治区")
            .trim_end_matches("特别行政区");
        if !short.is_empty() && value.contains(short) {
            return Some(province.to_string());
        }
    }
    None
}
