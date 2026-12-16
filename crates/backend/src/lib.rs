pub mod gemini_llm;
pub mod storage;

pub use engine::{analyzer, gemini, guardrails, prompts};

use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::{header, HeaderValue, Method, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use shared::sample_data::{SAMPLE_METRICS_CSV, SAMPLE_NGO_NAME, SAMPLE_WHATSAPP_TXT};
use shared::{
    AnalysisRun, AnalyzeRequest, ApiErrorBody, AskRequest, AskResponse, ChatTurn, HealthResponse,
};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tracing::warn;
use uuid::Uuid;

use crate::analyzer::{analyze_inputs, deterministic_fallback_findings, AnalyzerError};
use crate::gemini_llm::GeminiClient;
use crate::guardrails::deterministic_fallback_ask;
use crate::storage::{StorageBackend, StorageError};

pub const MAX_REQUEST_BYTES: usize = 2 * 1024 * 1024; // 2 MiB hard limit

#[derive(Clone)]
pub struct AppState {
    pub storage: Arc<dyn StorageBackend>,
    pub gemini: GeminiClient,
}

pub fn build_router(state: AppState, allowed_origin: &str) -> Router {
    let cors = build_cors_layer(allowed_origin);

    Router::new()
        .route("/health", get(health_handler))
        .route("/analyze", post(analyze_handler))
        .route("/ask", post(ask_handler))
        .route("/runs/{run_id}", get(get_run_handler))
        .layer(DefaultBodyLimit::max(MAX_REQUEST_BYTES))
        .layer(cors)
        .with_state(state)
}

fn build_cors_layer(allowed_origin: &str) -> CorsLayer {
    let origins: Vec<HeaderValue> = allowed_origin
        .split(',')
        .filter_map(|s| HeaderValue::from_str(s.trim()).ok())
        .collect();

    let allow_origin = if origins.is_empty() {
        AllowOrigin::exact(HeaderValue::from_static("http://127.0.0.1:8081"))
    } else {
        AllowOrigin::list(origins)
    };

    CorsLayer::new()
        .allow_origin(allow_origin)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([header::CONTENT_TYPE])
}

async fn health_handler(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        mode: state.storage.mode_name().to_string(),
        llm_configured: state.gemini.is_configured(),
    })
}

async fn analyze_handler(
    State(state): State<AppState>,
    Json(req): Json<AnalyzeRequest>,
) -> Result<Json<AnalysisRun>, (StatusCode, Json<ApiErrorBody>)> {
    let (ngo_name, csv_data, whatsapp_notes) = if req.use_sample {
        (
            SAMPLE_NGO_NAME.to_string(),
            SAMPLE_METRICS_CSV.to_string(),
            SAMPLE_WHATSAPP_TXT.to_string(),
        )
    } else {
        let ngo = req.ngo_name.trim().to_string();
        if ngo.is_empty() {
            return Err(api_err(
                StatusCode::BAD_REQUEST,
                "INVALID_INPUT",
                "NGO name cannot be empty",
            ));
        }
        (ngo, req.csv_data, req.whatsapp_notes)
    };

    let det = analyze_inputs(&csv_data, &whatsapp_notes).map_err(|e| match e {
        AnalyzerError::CsvTooLarge | AnalyzerError::WhatsAppTooLarge => {
            api_err(StatusCode::PAYLOAD_TOO_LARGE, "PAYLOAD_TOO_LARGE", e.to_string())
        }
        _ => api_err(StatusCode::BAD_REQUEST, "INVALID_CSV_OR_NOTES", e.to_string()),
    })?;

    let run_id = Uuid::new_v4().to_string();
    let s3_csv_key = state
        .storage
        .save_raw_inputs(&run_id, &csv_data, &whatsapp_notes)
        .await
        .map_err(|e| api_err(StatusCode::INTERNAL_SERVER_ERROR, "STORAGE_ERROR", e.to_string()))?;

    let findings = if state.gemini.is_configured() {
        match state.gemini.synthesize_findings(&ngo_name, &det).await {
            Ok(verified) => verified,
            Err(err) => {
                warn!(error = %err, "Gemini synthesis failed; falling back to deterministic findings");
                deterministic_fallback_findings(&det)
            }
        }
    } else {
        deterministic_fallback_findings(&det)
    };

    let run = AnalysisRun {
        run_id: run_id.clone(),
        created_at: Utc::now().to_rfc3339(),
        ngo_name,
        s3_csv_key,
        summary: det.summary,
        deterministic_metrics: det.center_metrics,
        whatsapp_messages: det.whatsapp_messages,
        findings,
        chat_history: Vec::new(),
    };

    state
        .storage
        .put_run(&run)
        .await
        .map_err(|e| api_err(StatusCode::INTERNAL_SERVER_ERROR, "STORAGE_ERROR", e.to_string()))?;

    Ok(Json(run))
}

async fn ask_handler(
    State(state): State<AppState>,
    Json(req): Json<AskRequest>,
) -> Result<Json<AskResponse>, (StatusCode, Json<ApiErrorBody>)> {
    if req.question.trim().is_empty() {
        return Err(api_err(
            StatusCode::BAD_REQUEST,
            "EMPTY_QUESTION",
            "Question cannot be empty",
        ));
    }

    let run = state.storage.get_run(&req.run_id).await.map_err(|e| match e {
        StorageError::NotFound(_) => api_err(StatusCode::NOT_FOUND, "RUN_NOT_FOUND", e.to_string()),
        StorageError::Backend(msg) => api_err(StatusCode::INTERNAL_SERVER_ERROR, "STORAGE_ERROR", msg),
    })?;

    let resp = if state.gemini.is_configured() {
        match state.gemini.answer_question(&run, &req.question).await {
            Ok(verified) => verified,
            Err(err) => {
                warn!(error = %err, "Gemini Q&A failed; falling back to deterministic Q&A");
                deterministic_fallback_ask(&run, &req.question)
            }
        }
    } else {
        deterministic_fallback_ask(&run, &req.question)
    };

    let turn = ChatTurn {
        question: req.question,
        answer: resp.answer.clone(),
        citations: resp.citations.clone(),
        refused_due_to_data_gap: resp.refused_due_to_data_gap,
        timestamp: Utc::now().to_rfc3339(),
    };

    state
        .storage
        .append_chat(&run.run_id, turn)
        .await
        .map_err(|e| api_err(StatusCode::INTERNAL_SERVER_ERROR, "STORAGE_ERROR", e.to_string()))?;

    Ok(Json(resp))
}

async fn get_run_handler(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
) -> Result<Json<AnalysisRun>, (StatusCode, Json<ApiErrorBody>)> {
    let run = state.storage.get_run(&run_id).await.map_err(|e| match e {
        StorageError::NotFound(_) => api_err(StatusCode::NOT_FOUND, "RUN_NOT_FOUND", e.to_string()),
        StorageError::Backend(msg) => api_err(StatusCode::INTERNAL_SERVER_ERROR, "STORAGE_ERROR", msg),
    })?;
    Ok(Json(run))
}

fn api_err(
    status: StatusCode,
    code: &str,
    message: impl Into<String>,
) -> (StatusCode, Json<ApiErrorBody>) {
    (
        status,
        Json(ApiErrorBody {
            error: message.into(),
            code: code.to_string(),
        }),
    )
}
