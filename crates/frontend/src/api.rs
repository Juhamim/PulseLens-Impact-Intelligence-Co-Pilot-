use gloo_net::http::Request;
use shared::{
    sample_data::{sample_preview_ask, sample_preview_run},
    AnalysisRun, AnalyzeRequest, ApiErrorBody, AskRequest, AskResponse, HealthResponse,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiOriginMode {
    LiveRemote,
    LocalBackend,
    OfflinePreview,
}

impl ApiOriginMode {
    pub fn label(&self) -> &'static str {
        match self {
            ApiOriginMode::LiveRemote => "Connected to Cloudflare Workers + Gemini API",
            ApiOriginMode::LocalBackend => "Connected to Local Rust API + Gemini",
            ApiOriginMode::OfflinePreview => "Phase 1 Offline Fixture Preview",
        }
    }
}

pub fn configured_api_base_url() -> Option<String> {
    if let Some(compile_url) = option_env!("PULSELENS_API_URL") {
        let trimmed = compile_url.trim().trim_end_matches('/');
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }

    if let Some(window) = web_sys::window() {
        if let Some(doc) = window.document()
            && let Ok(Some(meta)) = doc.query_selector("meta[name='pulselens-api-url']")
            && let Some(content) = meta.get_attribute("content")
        {
            let trimmed = content.trim().trim_end_matches('/');
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
        let loc = window.location();
        if let Ok(hostname) = loc.hostname()
            && (hostname == "127.0.0.1" || hostname == "localhost")
            && let Ok(port) = loc.port()
            && (port == "8080" || port == "8081")
        {
            return Some("http://127.0.0.1:3000".to_string());
        }
    }

    // Same-origin deployment on Cloudflare Workers Static Assets (or wrangler dev :8787)
    Some(String::new())
}

fn is_localhost_url(url: &str) -> bool {
    url.starts_with("http://127.0.0.1") || url.starts_with("http://localhost")
}

fn allow_preview_fallback() -> bool {
    cfg!(any(feature = "offline_preview", debug_assertions))
}

pub async fn check_health() -> Option<(HealthResponse, ApiOriginMode)> {
    let base = configured_api_base_url()?;
    let url = format!("{base}/health");
    let resp = Request::get(&url).send().await.ok()?;
    if !resp.ok() {
        return None;
    }
    let health = resp.json::<HealthResponse>().await.ok()?;
    let mode = if is_localhost_url(&base) {
        ApiOriginMode::LocalBackend
    } else {
        ApiOriginMode::LiveRemote
    };
    Some((health, mode))
}

pub async fn analyze_program(
    request: AnalyzeRequest,
) -> Result<(AnalysisRun, ApiOriginMode), String> {
    if let Some(base) = configured_api_base_url() {
        let url = format!("{base}/analyze");
        let send_res = Request::post(&url)
            .header("Content-Type", "application/json")
            .json(&request)
            .map_err(|e| format!("Failed to serialize analysis request: {e}"))?
            .send()
            .await;

        match send_res {
            Ok(resp) => {
                if resp.ok() {
                    let run = resp
                        .json::<AnalysisRun>()
                        .await
                        .map_err(|e| format!("Invalid API response payload: {e}"))?;
                    let mode = if is_localhost_url(&base) {
                        ApiOriginMode::LocalBackend
                    } else {
                        ApiOriginMode::LiveRemote
                    };
                    return Ok((run, mode));
                }
                let err_msg = extract_error_message(resp).await;
                return Err(err_msg);
            }
            Err(network_err) => {
                if request.use_sample && allow_preview_fallback() {
                    return Ok((sample_preview_run(), ApiOriginMode::OfflinePreview));
                }
                return Err(format!(
                    "Unable to reach PulseLens backend ({url}): {network_err}. Start the Rust backend with LOCAL_DEV=1 or use 1-Click Sample Preview."
                ));
            }
        }
    }

    if request.use_sample && allow_preview_fallback() {
        return Ok((sample_preview_run(), ApiOriginMode::OfflinePreview));
    }

    Err("No PulseLens API endpoint configured (PULSELENS_API_URL is unset).".to_string())
}

pub async fn ask_program(
    request: AskRequest,
    current_mode: ApiOriginMode,
) -> Result<AskResponse, String> {
    if current_mode == ApiOriginMode::OfflinePreview && allow_preview_fallback() {
        return Ok(sample_preview_ask(&request.run_id, &request.question));
    }

    let base = configured_api_base_url()
        .ok_or_else(|| "No PulseLens API endpoint configured.".to_string())?;
    let url = format!("{base}/ask");

    let send_res = Request::post(&url)
        .header("Content-Type", "application/json")
        .json(&request)
        .map_err(|e| format!("Failed to serialize question: {e}"))?
        .send()
        .await;

    match send_res {
        Ok(resp) => {
            if resp.ok() {
                resp.json::<AskResponse>()
                    .await
                    .map_err(|e| format!("Invalid Q&A response payload: {e}"))
            } else {
                Err(extract_error_message(resp).await)
            }
        }
        Err(network_err) => {
            if request.run_id == "sample-udaan-preview" && allow_preview_fallback() {
                return Ok(sample_preview_ask(&request.run_id, &request.question));
            }
            Err(format!("Failed to reach Q&A endpoint ({url}): {network_err}"))
        }
    }
}

async fn extract_error_message(resp: gloo_net::http::Response) -> String {
    let status = resp.status();
    if let Ok(err_body) = resp.json::<ApiErrorBody>().await {
        return format!("{} ({})", err_body.error, err_body.code);
    }
    if let Ok(text) = resp.text().await
        && !text.trim().is_empty()
    {
        return format!("Server returned HTTP {status}: {text}");
    }
    format!("Server returned HTTP {status}")
}
