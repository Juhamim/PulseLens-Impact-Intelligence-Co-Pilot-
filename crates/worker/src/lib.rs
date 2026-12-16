use engine::analyzer::{analyze_inputs, deterministic_fallback_findings, AnalyzerError};
use engine::gemini::{
    build_analyze_gemini_request, build_ask_gemini_request, gemini_endpoint_url,
    parse_and_verify_analyze_response, parse_and_verify_ask_response, DEFAULT_GEMINI_BASE_URL,
    DEFAULT_GEMINI_MODEL,
};
use engine::guardrails::deterministic_fallback_ask;
use serde::Deserialize;
use shared::sample_data::{SAMPLE_METRICS_CSV, SAMPLE_NGO_NAME, SAMPLE_WHATSAPP_TXT};
use shared::{
    AnalysisRun, AnalyzeRequest, ApiErrorBody, AskRequest, ChatTurn, HealthResponse,
};
use wasm_bindgen::JsValue;
use worker::wasm_bindgen::JsCast;
use worker::*;

const MAX_REQUEST_BYTES: usize = 2 * 1024 * 1024;

#[derive(Deserialize)]
struct D1RunRow {
    run_payload: String,
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    console_error_panic_hook_set();
    let method = req.method();
    let path = req.path();

    // Serve static frontend WASM/CSS/HTML via Cloudflare Workers Static Assets
    if (method == Method::Get || method == Method::Head) && !is_api_route(&path) {
        return env.assets("ASSETS")?.fetch_request(req).await;
    }

    if method == Method::Options {
        return add_cors_headers(Response::empty()?.with_status(204), &env);
    }

    let response = match (method, path.as_str()) {
        (Method::Get, "/health") | (Method::Get, "/api/health") => handle_health(&env),
        (Method::Post, "/analyze") | (Method::Post, "/api/analyze") => {
            handle_analyze(req, &env).await
        }
        (Method::Post, "/ask") | (Method::Post, "/api/ask") => handle_ask(req, &env).await,
        (Method::Get, p) if p.starts_with("/runs/") || p.starts_with("/api/runs/") => {
            let run_id = p
                .trim_start_matches("/api")
                .trim_start_matches("/runs/")
                .trim();
            handle_get_run(run_id, &env).await
        }
        _ => json_error(404, "NOT_FOUND", "Endpoint not found"),
    }?;

    add_cors_headers(response, &env)
}

fn console_error_panic_hook_set() {
    // Worker runtime captures panics cleanly via console_error; no-op hook needed
}

fn is_api_route(path: &str) -> bool {
    path == "/health"
        || path == "/api/health"
        || path == "/analyze"
        || path == "/api/analyze"
        || path == "/ask"
        || path == "/api/ask"
        || path.starts_with("/runs/")
        || path.starts_with("/api/runs/")
}

fn add_cors_headers(mut resp: Response, env: &Env) -> Result<Response> {
    let origin = env
        .var("ALLOWED_ORIGIN")
        .ok()
        .map(|v| v.to_string())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "*".to_string());
    let headers = resp.headers_mut();
    headers.set("Access-Control-Allow-Origin", &origin)?;
    headers.set("Access-Control-Allow-Methods", "GET, POST, OPTIONS")?;
    headers.set("Access-Control-Allow-Headers", "Content-Type")?;
    Ok(resp)
}

fn handle_health(env: &Env) -> Result<Response> {
    let llm_configured = gemini_api_key(env).is_some();
    Response::from_json(&HealthResponse {
        status: "ok".to_string(),
        mode: "cloudflare".to_string(),
        llm_configured,
    })
}

async fn handle_analyze(mut req: Request, env: &Env) -> Result<Response> {
    let body_bytes = match req.bytes().await {
        Ok(b) => b,
        Err(e) => return json_error(400, "INVALID_BODY", format!("Failed to read body: {e}")),
    };
    if body_bytes.len() > MAX_REQUEST_BYTES {
        return json_error(
            413,
            "PAYLOAD_TOO_LARGE",
            "Request exceeds maximum 2 MiB payload limit",
        );
    }
    let payload: AnalyzeRequest = match serde_json::from_slice(&body_bytes) {
        Ok(p) => p,
        Err(e) => return json_error(400, "INVALID_JSON", format!("Invalid JSON: {e}")),
    };

    let (ngo_name, csv_data, whatsapp_notes) = if payload.use_sample {
        (
            SAMPLE_NGO_NAME.to_string(),
            SAMPLE_METRICS_CSV.to_string(),
            SAMPLE_WHATSAPP_TXT.to_string(),
        )
    } else {
        let ngo = payload.ngo_name.trim().to_string();
        if ngo.is_empty() {
            return json_error(400, "INVALID_INPUT", "NGO name cannot be empty");
        }
        (ngo, payload.csv_data, payload.whatsapp_notes)
    };

    let det = match analyze_inputs(&csv_data, &whatsapp_notes) {
        Ok(d) => d,
        Err(AnalyzerError::CsvTooLarge) | Err(AnalyzerError::WhatsAppTooLarge) => {
            return json_error(413, "PAYLOAD_TOO_LARGE", "Input exceeds maximum row/line cap")
        }
        Err(e) => return json_error(400, "INVALID_CSV_OR_NOTES", e.to_string()),
    };

    let run_id = random_uuid();
    let created_at = now_iso_string();

    // Archive raw uploads to Cloudflare R2
    let r2_key = save_to_r2(env, &run_id, &csv_data, &whatsapp_notes).await?;

    // Synthesize findings via Gemini API (or deterministic fallback if secret unset / transient error)
    let findings = if let Some(api_key) = gemini_api_key(env) {
        match call_gemini_analyze(env, &api_key, &ngo_name, &det).await {
            Ok(verified) => verified,
            Err(err) => {
                console_warn!("Gemini synthesis failed; using deterministic fallback: {err}");
                deterministic_fallback_findings(&det)
            }
        }
    } else {
        deterministic_fallback_findings(&det)
    };

    let run = AnalysisRun {
        run_id: run_id.clone(),
        created_at,
        ngo_name,
        s3_csv_key: r2_key,
        summary: det.summary,
        deterministic_metrics: det.center_metrics,
        whatsapp_messages: det.whatsapp_messages,
        findings,
        chat_history: Vec::new(),
    };

    save_run_to_d1(env, &run).await?;
    Response::from_json(&run)
}

async fn handle_ask(mut req: Request, env: &Env) -> Result<Response> {
    let body_bytes = match req.bytes().await {
        Ok(b) => b,
        Err(e) => return json_error(400, "INVALID_BODY", format!("Failed to read body: {e}")),
    };
    if body_bytes.len() > MAX_REQUEST_BYTES {
        return json_error(413, "PAYLOAD_TOO_LARGE", "Request exceeds 2 MiB limit");
    }
    let ask_req: AskRequest = match serde_json::from_slice(&body_bytes) {
        Ok(r) => r,
        Err(e) => return json_error(400, "INVALID_JSON", format!("Invalid JSON: {e}")),
    };
    if ask_req.question.trim().is_empty() {
        return json_error(400, "EMPTY_QUESTION", "Question cannot be empty");
    }

    let mut run = match load_run_from_d1(env, &ask_req.run_id).await? {
        Some(r) => r,
        None => {
            return json_error(
                404,
                "RUN_NOT_FOUND",
                format!("Analysis run '{}' not found", ask_req.run_id),
            )
        }
    };

    let resp = if let Some(api_key) = gemini_api_key(env) {
        match call_gemini_ask(env, &api_key, &run, &ask_req.question).await {
            Ok(verified) => verified,
            Err(err) => {
                console_warn!("Gemini Q&A failed; using deterministic fallback: {err}");
                deterministic_fallback_ask(&run, &ask_req.question)
            }
        }
    } else {
        deterministic_fallback_ask(&run, &ask_req.question)
    };

    run.chat_history.push(ChatTurn {
        question: ask_req.question,
        answer: resp.answer.clone(),
        citations: resp.citations.clone(),
        refused_due_to_data_gap: resp.refused_due_to_data_gap,
        timestamp: now_iso_string(),
    });
    update_run_chat_in_d1(env, &run).await?;

    Response::from_json(&resp)
}

async fn handle_get_run(run_id: &str, env: &Env) -> Result<Response> {
    if run_id.is_empty() {
        return json_error(400, "INVALID_RUN_ID", "Missing run_id");
    }
    match load_run_from_d1(env, run_id).await? {
        Some(run) => Response::from_json(&run),
        None => json_error(404, "RUN_NOT_FOUND", format!("Analysis run '{run_id}' not found")),
    }
}

async fn save_to_r2(
    env: &Env,
    run_id: &str,
    csv_data: &str,
    whatsapp_notes: &str,
) -> Result<Option<String>> {
    let bucket = match env.bucket("PULSELENS_UPLOADS") {
        Ok(b) => b,
        Err(_) => return Ok(None),
    };
    let csv_key = format!("runs/{run_id}/metrics.csv");
    let wa_key = format!("runs/{run_id}/whatsapp.txt");
    bucket
        .put(&csv_key, csv_data.as_bytes().to_vec())
        .execute()
        .await?;
    bucket
        .put(&wa_key, whatsapp_notes.as_bytes().to_vec())
        .execute()
        .await?;
    Ok(Some(format!("r2://{csv_key}")))
}

async fn save_run_to_d1(env: &Env, run: &AnalysisRun) -> Result<()> {
    let db = env.d1("PULSELENS_DB")?;
    let payload_json = serde_json::to_string(run)
        .map_err(|e| Error::RustError(format!("Serialize AnalysisRun: {e}")))?;
    let chat_json = serde_json::to_string(&run.chat_history)
        .map_err(|e| Error::RustError(format!("Serialize chat_history: {e}")))?;

    db.prepare(
        "INSERT OR REPLACE INTO pulselens_runs (run_id, created_at, ngo_name, r2_csv_key, chat_history, run_payload) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )
    .bind(&[
        JsValue::from_str(&run.run_id),
        JsValue::from_str(&run.created_at),
        JsValue::from_str(&run.ngo_name),
        run.s3_csv_key
            .as_deref()
            .map(JsValue::from_str)
            .unwrap_or(JsValue::NULL),
        JsValue::from_str(&chat_json),
        JsValue::from_str(&payload_json),
    ])?
    .run()
    .await?;
    Ok(())
}

async fn load_run_from_d1(env: &Env, run_id: &str) -> Result<Option<AnalysisRun>> {
    let db = env.d1("PULSELENS_DB")?;
    let row: Option<D1RunRow> = db
        .prepare("SELECT run_payload FROM pulselens_runs WHERE run_id = ?1")
        .bind(&[JsValue::from_str(run_id)])?
        .first(None)
        .await?;

    match row {
        Some(r) => {
            let parsed = serde_json::from_str::<AnalysisRun>(&r.run_payload)
                .map_err(|e| Error::RustError(format!("Corrupt D1 payload: {e}")))?;
            Ok(Some(parsed))
        }
        None => Ok(None),
    }
}

async fn update_run_chat_in_d1(env: &Env, run: &AnalysisRun) -> Result<()> {
    let db = env.d1("PULSELENS_DB")?;
    let payload_json = serde_json::to_string(run)
        .map_err(|e| Error::RustError(format!("Serialize AnalysisRun: {e}")))?;
    let chat_json = serde_json::to_string(&run.chat_history)
        .map_err(|e| Error::RustError(format!("Serialize chat_history: {e}")))?;

    db.prepare("UPDATE pulselens_runs SET chat_history = ?1, run_payload = ?2 WHERE run_id = ?3")
        .bind(&[
            JsValue::from_str(&chat_json),
            JsValue::from_str(&payload_json),
            JsValue::from_str(&run.run_id),
        ])?
        .run()
        .await?;
    Ok(())
}

async fn call_gemini_analyze(
    env: &Env,
    api_key: &str,
    ngo_name: &str,
    det: &engine::analyzer::DeterministicOutput,
) -> std::result::Result<shared::AnalysisFindings, String> {
    let req_payload = build_analyze_gemini_request(ngo_name, det).map_err(|e| e.to_string())?;
    let raw_body = fetch_gemini_json(env, api_key, &req_payload).await?;
    parse_and_verify_analyze_response(&raw_body, det)
}

async fn call_gemini_ask(
    env: &Env,
    api_key: &str,
    run: &AnalysisRun,
    question: &str,
) -> std::result::Result<shared::AskResponse, String> {
    let req_payload = build_ask_gemini_request(run, question).map_err(|e| e.to_string())?;
    let raw_body = fetch_gemini_json(env, api_key, &req_payload).await?;
    parse_and_verify_ask_response(&raw_body, run, question)
}

async fn fetch_gemini_json<T: serde::Serialize>(
    env: &Env,
    api_key: &str,
    payload: &T,
) -> std::result::Result<String, String> {
    let base_url = env
        .var("GEMINI_API_BASE_URL")
        .ok()
        .map(|v| v.to_string())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_GEMINI_BASE_URL.to_string());
    let model = env
        .var("GEMINI_MODEL")
        .ok()
        .map(|v| v.to_string())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_GEMINI_MODEL.to_string());

    let url = gemini_endpoint_url(&base_url, &model);
    let body_str = serde_json::to_string(payload).map_err(|e| e.to_string())?;

    let headers = Headers::new();
    headers
        .set("Content-Type", "application/json")
        .map_err(|e| e.to_string())?;
    headers
        .set("x-goog-api-key", api_key)
        .map_err(|e| e.to_string())?;

    let mut init = RequestInit::new();
    init.with_method(Method::Post);
    init.with_headers(headers);
    init.with_body(Some(JsValue::from_str(&body_str)));

    let request = Request::new_with_init(&url, &init).map_err(|e| e.to_string())?;
    let mut resp = Fetch::Request(request)
        .send()
        .await
        .map_err(|e| format!("Gemini fetch failed: {e}"))?;

    let status = resp.status_code();
    let text = resp.text().await.map_err(|e| e.to_string())?;
    if !(200..300).contains(&status) {
        let snippet: String = text.chars().take(300).collect();
        return Err(format!("Gemini API HTTP {status}: {snippet}"));
    }
    Ok(text)
}

fn gemini_api_key(env: &Env) -> Option<String> {
    env.secret("GEMINI_API_KEY")
        .ok()
        .map(|s| s.to_string())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn json_error(status: u16, code: &str, message: impl Into<String>) -> Result<Response> {
    let body = ApiErrorBody {
        error: message.into(),
        code: code.to_string(),
    };
    Ok(Response::from_json(&body)?.with_status(status))
}

fn now_iso_string() -> String {
    js_sys::Date::new_0()
        .to_iso_string()
        .as_string()
        .unwrap_or_else(|| "1970-01-01T00:00:00Z".to_string())
}

fn random_uuid() -> String {
    let global = js_sys::global();
    if let Ok(crypto) = js_sys::Reflect::get(&global, &JsValue::from_str("crypto"))
        && let Ok(func) = js_sys::Reflect::get(&crypto, &JsValue::from_str("randomUUID"))
        && let Some(fn_ref) = func.dyn_ref::<js_sys::Function>()
        && let Ok(val) = fn_ref.call0(&crypto)
        && let Some(uuid) = val.as_string()
    {
        return uuid;
    }
    format!("run-{}", js_sys::Date::now() as u64)
}
