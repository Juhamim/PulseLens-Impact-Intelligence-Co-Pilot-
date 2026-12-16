use std::time::Duration;

use engine::analyzer::DeterministicOutput;
use engine::gemini::{
    build_analyze_gemini_request, build_ask_gemini_request, gemini_endpoint_url,
    parse_and_verify_analyze_response, parse_and_verify_ask_response, DEFAULT_GEMINI_BASE_URL,
    DEFAULT_GEMINI_MODEL,
};
use reqwest::Client;
use shared::{AnalysisFindings, AnalysisRun, AskResponse};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LlmError {
    #[error("GEMINI_API_KEY is not configured")]
    MissingApiKey,
    #[error("Gemini HTTP request failed: {0}")]
    Http(String),
    #[error("Gemini API returned non-success status {status}: {body}")]
    ApiStatus { status: u16, body: String },
    #[error("Failed to parse Gemini JSON output: {0}")]
    InvalidJson(String),
}

#[derive(Clone)]
pub struct GeminiClient {
    http: Client,
    api_key: Option<String>,
    base_url: String,
    model: String,
}

impl GeminiClient {
    pub fn from_env() -> Self {
        let api_key = std::env::var("GEMINI_API_KEY")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let base_url = std::env::var("GEMINI_API_BASE_URL")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| DEFAULT_GEMINI_BASE_URL.to_string());
        let model = std::env::var("GEMINI_MODEL")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| DEFAULT_GEMINI_MODEL.to_string());

        let http = Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .expect("reqwest client must build");

        Self {
            http,
            api_key,
            base_url,
            model,
        }
    }

    pub fn without_api_key() -> Self {
        Self {
            http: Client::new(),
            api_key: None,
            base_url: DEFAULT_GEMINI_BASE_URL.to_string(),
            model: DEFAULT_GEMINI_MODEL.to_string(),
        }
    }

    pub fn is_configured(&self) -> bool {
        self.api_key.is_some()
    }

    pub async fn synthesize_findings(
        &self,
        ngo_name: &str,
        det: &DeterministicOutput,
    ) -> Result<AnalysisFindings, LlmError> {
        let payload = build_analyze_gemini_request(ngo_name, det)
            .map_err(|e| LlmError::InvalidJson(e.to_string()))?;
        let raw_body = self.post_generate_content(&payload).await?;
        parse_and_verify_analyze_response(&raw_body, det).map_err(LlmError::InvalidJson)
    }

    pub async fn answer_question(
        &self,
        run: &AnalysisRun,
        question: &str,
    ) -> Result<AskResponse, LlmError> {
        let payload = build_ask_gemini_request(run, question)
            .map_err(|e| LlmError::InvalidJson(e.to_string()))?;
        let raw_body = self.post_generate_content(&payload).await?;
        parse_and_verify_ask_response(&raw_body, run, question).map_err(LlmError::InvalidJson)
    }

    async fn post_generate_content<T: serde::Serialize>(
        &self,
        payload: &T,
    ) -> Result<String, LlmError> {
        let api_key = self.api_key.as_ref().ok_or(LlmError::MissingApiKey)?;
        let url = gemini_endpoint_url(&self.base_url, &self.model);

        let resp = self
            .http
            .post(&url)
            .header("x-goog-api-key", api_key)
            .json(payload)
            .send()
            .await
            .map_err(|e| LlmError::Http(e.to_string()))?;

        let status = resp.status();
        let body_text = resp
            .text()
            .await
            .map_err(|e| LlmError::Http(e.to_string()))?;

        if !status.is_success() {
            return Err(LlmError::ApiStatus {
                status: status.as_u16(),
                body: body_text.chars().take(300).collect(),
            });
        }

        Ok(body_text)
    }
}
