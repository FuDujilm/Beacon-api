use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::error::ApiResult;

#[derive(Debug, Clone)]
pub struct LlmClient {
    client: reqwest::Client,
    base_url: String,
    api_key: Option<String>,
    model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmArticleInput {
    pub title: String,
    pub province: Option<String>,
    pub source_name: String,
    pub source_url: String,
    pub published_at: Option<String>,
    pub content_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmArticleExtraction {
    pub content_type: String,
    pub summary: Option<String>,
    pub exam_level: Option<String>,
    pub status: Option<String>,
    pub registration_start: Option<String>,
    pub registration_end: Option<String>,
    pub exam_time: Option<String>,
    pub venue: Option<String>,
    pub tags: Vec<String>,
    pub confidence: f32,
    pub standard_json: Value,
    pub raw_output: Option<Value>,
    pub model: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[derive(Debug, Deserialize)]
struct ChatMessage {
    content: String,
}

impl LlmClient {
    pub fn new(
        client: reqwest::Client,
        base_url: String,
        api_key: Option<String>,
        model: String,
    ) -> Self {
        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key,
            model,
        }
    }

    pub async fn extract_article(
        &self,
        input: &LlmArticleInput,
    ) -> ApiResult<Option<LlmArticleExtraction>> {
        let Some(api_key) = &self.api_key else {
            return Ok(None);
        };

        let content_text = input.content_text.chars().take(6000).collect::<String>();
        let user_payload = json!({
            "title": input.title,
            "province": input.province,
            "source_name": input.source_name,
            "source_url": input.source_url,
            "published_at": input.published_at,
            "content_text": content_text
        });
        let body = json!({
            "model": self.model,
            "temperature": 0.1,
            "response_format": { "type": "json_object" },
            "messages": [
                {
                    "role": "system",
                    "content": "你是业余无线电资讯清洗器。只输出标准 JSON，不输出 Markdown。JSON 必须包含：classification{content_type,summary,tags,confidence}，location{province,city}，exam{is_exam,level,status,registration_start,registration_end,exam_time,venue,signup_url}，license_renewal{is_license_renewal,batch,deadline}，source{title,source_name,source_url,published_at}，quality{needs_review,reasons}。content_type 只能是 exam_info/license_renewal/policy/activity/other；status 只能是 open/closed/scheduled/finished/cancelled/unknown；无值用 null。"
                },
                {
                    "role": "user",
                    "content": user_payload.to_string()
                }
            ]
        });

        let response = self
            .client
            .post(format!("{}/chat/completions", self.base_url))
            .bearer_auth(api_key)
            .json(&body)
            .send()
            .await
            .map_err(|err| crate::error::ApiError::Crawl(err.to_string()))?;

        if !response.status().is_success() {
            return Err(crate::error::ApiError::Crawl(format!(
                "LLM returned HTTP {}",
                response.status()
            )));
        }

        let completion: ChatCompletionResponse = response
            .json()
            .await
            .map_err(|err| crate::error::ApiError::Crawl(err.to_string()))?;
        let Some(content) = completion
            .choices
            .first()
            .map(|choice| &choice.message.content)
        else {
            return Ok(None);
        };
        let raw_output: Value = serde_json::from_str(content)
            .map_err(|err| crate::error::ApiError::Crawl(format!("LLM JSON 解析失败：{err}")))?;

        let classification = raw_output.get("classification").unwrap_or(&raw_output);
        let exam = raw_output.get("exam").unwrap_or(&raw_output);
        Ok(Some(LlmArticleExtraction {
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
                .get("exam_level")
                .or_else(|| exam.get("level"))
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
            standard_json: raw_output.clone(),
            raw_output: Some(raw_output),
            model: Some(self.model.clone()),
        }))
    }
}
