use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use shared::{AnalysisFindings, AnalysisRun, AskResponse};

use crate::analyzer::DeterministicOutput;
use crate::guardrails::{
    build_analyze_user_prompt, build_ask_user_prompt, parse_json_payload,
    verify_and_sanitize_ask, verify_and_sanitize_findings, RawAskOutput,
};
use crate::prompts::{ANALYZE_SYSTEM_PROMPT, ASK_SYSTEM_PROMPT};

pub const DEFAULT_GEMINI_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";
pub const DEFAULT_GEMINI_MODEL: &str = "gemini-2.5-flash";

pub fn gemini_endpoint_url(base_url: &str, model: &str) -> String {
    let trimmed = base_url.trim().trim_end_matches('/');
    let clean_model = model.trim().trim_start_matches("models/");
    format!("{trimmed}/models/{clean_model}:generateContent")
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeminiGenerateRequest {
    pub system_instruction: GeminiContent,
    pub contents: Vec<GeminiContent>,
    pub generation_config: GeminiGenerationConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeminiContent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    pub parts: Vec<GeminiPart>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeminiPart {
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeminiGenerationConfig {
    pub temperature: f32,
    pub max_output_tokens: u32,
    pub response_mime_type: String,
    pub response_schema: Value,
}

#[derive(Debug, Deserialize)]
pub struct GeminiGenerateResponse {
    #[serde(default)]
    pub candidates: Vec<GeminiCandidate>,
}

#[derive(Debug, Deserialize)]
pub struct GeminiCandidate {
    pub content: Option<GeminiContent>,
}

pub fn build_analyze_gemini_request(
    ngo_name: &str,
    det: &DeterministicOutput,
) -> Result<GeminiGenerateRequest, serde_json::Error> {
    let user_prompt = build_analyze_user_prompt(ngo_name, det)?;
    Ok(GeminiGenerateRequest {
        system_instruction: GeminiContent {
            role: None,
            parts: vec![GeminiPart {
                text: Some(ANALYZE_SYSTEM_PROMPT.to_string()),
            }],
        },
        contents: vec![GeminiContent {
            role: Some("user".to_string()),
            parts: vec![GeminiPart {
                text: Some(user_prompt),
            }],
        }],
        generation_config: GeminiGenerationConfig {
            temperature: 0.1,
            max_output_tokens: 4096,
            response_mime_type: "application/json".to_string(),
            response_schema: gemini_analyze_response_schema(),
        },
    })
}

pub fn build_ask_gemini_request(
    run: &AnalysisRun,
    question: &str,
) -> Result<GeminiGenerateRequest, serde_json::Error> {
    let user_prompt = build_ask_user_prompt(run, question)?;
    Ok(GeminiGenerateRequest {
        system_instruction: GeminiContent {
            role: None,
            parts: vec![GeminiPart {
                text: Some(ASK_SYSTEM_PROMPT.to_string()),
            }],
        },
        contents: vec![GeminiContent {
            role: Some("user".to_string()),
            parts: vec![GeminiPart {
                text: Some(user_prompt),
            }],
        }],
        generation_config: GeminiGenerationConfig {
            temperature: 0.1,
            max_output_tokens: 2048,
            response_mime_type: "application/json".to_string(),
            response_schema: gemini_ask_response_schema(),
        },
    })
}

pub fn extract_gemini_text(raw_body: &str) -> Result<String, String> {
    let resp: GeminiGenerateResponse =
        serde_json::from_str(raw_body).map_err(|e| format!("Unexpected Gemini envelope: {e}"))?;
    let parts = resp
        .candidates
        .into_iter()
        .next()
        .and_then(|c| c.content)
        .map(|c| c.parts)
        .unwrap_or_default();

    let combined: String = parts
        .into_iter()
        .filter_map(|p| p.text)
        .collect::<Vec<_>>()
        .join("");

    if combined.trim().is_empty() {
        Err("Gemini response contained no text parts".to_string())
    } else {
        Ok(combined)
    }
}

pub fn parse_and_verify_analyze_response(
    raw_body: &str,
    det: &DeterministicOutput,
) -> Result<AnalysisFindings, String> {
    let text = extract_gemini_text(raw_body)?;
    let parsed: AnalysisFindings = parse_json_payload(&text)?;
    Ok(verify_and_sanitize_findings(parsed, det))
}

pub fn parse_and_verify_ask_response(
    raw_body: &str,
    run: &AnalysisRun,
    question: &str,
) -> Result<AskResponse, String> {
    let text = extract_gemini_text(raw_body)?;
    let parsed: RawAskOutput = parse_json_payload(&text)?;
    Ok(verify_and_sanitize_ask(parsed, run, question))
}

pub fn gemini_analyze_response_schema() -> Value {
    json!({
        "type": "OBJECT",
        "properties": {
            "executive_summary": { "type": "STRING" },
            "decision_cards": {
                "type": "ARRAY",
                "items": {
                    "type": "OBJECT",
                    "properties": {
                        "center_name": { "type": "STRING" },
                        "category": {
                            "type": "STRING",
                            "enum": ["CRITICAL_DIVERGENCE", "WATCH_DROPOFF", "BRIGHT_SPOT", "ON_TRACK"]
                        },
                        "headline": { "type": "STRING" },
                        "verified_metrics": {
                            "type": "ARRAY",
                            "items": { "type": "STRING" }
                        },
                        "field_evidence": {
                            "type": "ARRAY",
                            "items": {
                                "type": "OBJECT",
                                "properties": {
                                    "date": { "type": "STRING" },
                                    "sender": { "type": "STRING" },
                                    "quote": { "type": "STRING" }
                                },
                                "required": ["date", "sender", "quote"]
                            }
                        },
                        "recommended_action": { "type": "STRING" },
                        "confidence": {
                            "type": "STRING",
                            "enum": ["HIGH", "MEDIUM", "INSUFFICIENT_DATA"]
                        }
                    },
                    "required": [
                        "center_name",
                        "category",
                        "headline",
                        "verified_metrics",
                        "field_evidence",
                        "recommended_action",
                        "confidence"
                    ]
                }
            },
            "data_gaps": {
                "type": "ARRAY",
                "items": {
                    "type": "OBJECT",
                    "properties": {
                        "center_name": { "type": "STRING" },
                        "missing_metric": { "type": "STRING" },
                        "impact_on_analysis": { "type": "STRING" },
                        "next_step": { "type": "STRING" }
                    },
                    "required": ["center_name", "missing_metric", "impact_on_analysis", "next_step"]
                }
            }
        },
        "required": ["executive_summary", "decision_cards", "data_gaps"]
    })
}

pub fn gemini_ask_response_schema() -> Value {
    json!({
        "type": "OBJECT",
        "properties": {
            "answer": { "type": "STRING" },
            "citations": {
                "type": "ARRAY",
                "items": {
                    "type": "OBJECT",
                    "properties": {
                        "source": { "type": "STRING" },
                        "date": { "type": "STRING", "nullable": true },
                        "sender": { "type": "STRING", "nullable": true },
                        "detail": { "type": "STRING" }
                    },
                    "required": ["source", "detail"]
                }
            },
            "refused_due_to_data_gap": { "type": "BOOLEAN" }
        },
        "required": ["answer", "citations", "refused_due_to_data_gap"]
    })
}
