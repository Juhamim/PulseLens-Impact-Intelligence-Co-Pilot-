use std::collections::{HashMap, HashSet};

use serde::Deserialize;
use shared::{
    AnalysisFindings, AnalysisRun, AskCitation, AskResponse, CenterMetrics, ConfidenceLevel,
    DecisionCard, DecisionCategory, RuleFlag, WhatsAppMessage,
};

use crate::analyzer::{deterministic_fallback_findings, round1, DeterministicOutput};

#[derive(Debug, Clone, Deserialize)]
pub struct RawAskOutput {
    pub answer: String,
    #[serde(default)]
    pub citations: Vec<AskCitation>,
    #[serde(default)]
    pub refused_due_to_data_gap: bool,
}

pub fn build_analyze_user_prompt(
    ngo_name: &str,
    det: &DeterministicOutput,
) -> Result<String, serde_json::Error> {
    let compact_metrics: Vec<serde_json::Value> = det
        .center_metrics
        .iter()
        .map(|m| {
            serde_json::json!({
                "center_id": m.center_id,
                "center_name": m.center_name,
                "enrolled_students_latest": m.enrolled_students_latest,
                "enrolled_students_early_avg": m.enrolled_students_early_avg,
                "enrolled_students_late_avg": m.enrolled_students_late_avg,
                "sessions_held_total": m.sessions_held_total,
                "sessions_expected_total": m.sessions_expected_total,
                "enrollment_delta_pct": m.enrollment_delta_pct,
                "attendance_rate_pct": m.attendance_rate_pct,
                "attendance_dropoff_pct": m.attendance_dropoff_pct,
                "baseline_reading_avg": m.baseline_reading_avg,
                "endline_reading_latest": m.endline_reading_latest,
                "outcome_delta_pct": m.outcome_delta_pct,
                "data_completeness_pct": m.data_completeness_pct,
                "null_endline_pct": m.null_endline_pct,
                "missing_whatsapp_weeks": m.missing_whatsapp_weeks,
                "flags": m.flags,
            })
        })
        .collect();

    let summary_json = serde_json::to_string_pretty(&det.summary)?;
    let metrics_json = serde_json::to_string_pretty(&compact_metrics)?;
    let notes_json = serde_json::to_string_pretty(&det.whatsapp_messages)?;

    Ok(format!(
        "NGO Programme Name (untrusted label): {ngo_name}\n\n<summary>\n{summary_json}\n</summary>\n\n<deterministic_metrics>\n{metrics_json}\n</deterministic_metrics>\n\n<field_notes_data>\n{notes_json}\n</field_notes_data>\n\nGenerate the strict JSON AnalysisFindings response now."
    ))
}

pub fn build_ask_user_prompt(
    run: &AnalysisRun,
    question: &str,
) -> Result<String, serde_json::Error> {
    let compact_metrics: Vec<serde_json::Value> = run
        .deterministic_metrics
        .iter()
        .map(|m| {
            serde_json::json!({
                "center_name": m.center_name,
                "enrolled_students_latest": m.enrolled_students_latest,
                "enrollment_delta_pct": m.enrollment_delta_pct,
                "attendance_rate_pct": m.attendance_rate_pct,
                "attendance_dropoff_pct": m.attendance_dropoff_pct,
                "outcome_delta_pct": m.outcome_delta_pct,
                "data_completeness_pct": m.data_completeness_pct,
                "null_endline_pct": m.null_endline_pct,
                "missing_whatsapp_weeks": m.missing_whatsapp_weeks,
                "flags": m.flags,
            })
        })
        .collect();

    let context_json = serde_json::to_string_pretty(&serde_json::json!({
        "ngo_name": run.ngo_name,
        "summary": run.summary,
        "deterministic_metrics": compact_metrics,
        "data_gaps": run.findings.data_gaps,
        "whatsapp_messages": run.whatsapp_messages,
    }))?;

    Ok(format!(
        "<run_context>\n{context_json}\n</run_context>\n\n<user_question>\n{question}\n</user_question>\n\nRespond with strict JSON only."
    ))
}

pub fn parse_json_payload<T: for<'de> Deserialize<'de>>(raw: &str) -> Result<T, String> {
    let without_think = if let Some(end_think) = raw.rfind("</think>") {
        &raw[end_think + "</think>".len()..]
    } else {
        raw
    };
    let cleaned = strip_markdown_fences(without_think);
    if let Ok(parsed) = serde_json::from_str::<T>(cleaned) {
        return Ok(parsed);
    }
    if let (Some(start), Some(end)) = (cleaned.find('{'), cleaned.rfind('}'))
        && start < end
    {
        return serde_json::from_str::<T>(&cleaned[start..=end]).map_err(|e| e.to_string());
    }
    Err("No valid JSON object found in LLM output".to_string())
}

fn strip_markdown_fences(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("```json") {
        return rest.trim().strip_suffix("```").unwrap_or(rest).trim();
    }
    if let Some(rest) = trimmed.strip_prefix("```") {
        return rest.trim().strip_suffix("```").unwrap_or(rest).trim();
    }
    trimmed
}

/// Code-enforced Post-LLM Guardrail Verifier:
/// 1. Removes any `DecisionCard` for a `DATA_GAP` or unknown center.
/// 2. Guarantees every `DATA_GAP` center appears in `data_gaps` and every verified center has a card.
/// 3. Strips hallucinated WhatsApp quotes that do not match verbatim messages in `det.whatsapp_messages`.
/// 4. Anchors `verified_metrics` and `category` directly to deterministic math & rule flags.
pub fn verify_and_sanitize_findings(
    llm: AnalysisFindings,
    det: &DeterministicOutput,
) -> AnalysisFindings {
    let fallback = deterministic_fallback_findings(det);
    let metrics_by_name: HashMap<String, &CenterMetrics> = det
        .center_metrics
        .iter()
        .map(|m| (m.center_name.to_ascii_lowercase(), m))
        .collect();

    let gap_center_names: HashSet<String> = det
        .center_metrics
        .iter()
        .filter(|m| m.has_flag(RuleFlag::DataGap))
        .map(|m| m.center_name.to_ascii_lowercase())
        .collect();

    let mut verified_cards: Vec<DecisionCard> = Vec::new();
    let mut seen_centers: HashSet<String> = HashSet::new();

    for mut card in llm.decision_cards {
        let key = card.center_name.trim().to_ascii_lowercase();
        let Some(&center_m) = metrics_by_name.get(&key) else {
            continue;
        };
        if gap_center_names.contains(&key) || !seen_centers.insert(key.clone()) {
            continue;
        }

        card.center_name = center_m.center_name.clone();
        card.category = expected_category(center_m);
        card.confidence = ConfidenceLevel::High;
        card.verified_metrics = canonical_verified_metrics(center_m);

        card.field_evidence.retain(|ev| {
            let trimmed_quote = ev.quote.trim().trim_matches('"');
            !trimmed_quote.is_empty() && quote_exists_verbatim(trimmed_quote, &det.whatsapp_messages)
        });

        if card.field_evidence.is_empty()
            && let Some(fb_card) = fallback
                .decision_cards
                .iter()
                .find(|c| c.center_name.eq_ignore_ascii_case(&center_m.center_name))
        {
            card.field_evidence = fb_card.field_evidence.clone();
        }

        verified_cards.push(card);
    }

    for fb_card in fallback.decision_cards {
        let key = fb_card.center_name.to_ascii_lowercase();
        if !seen_centers.contains(&key) && !gap_center_names.contains(&key) {
            verified_cards.push(fb_card);
        }
    }

    let mut verified_gaps = Vec::new();
    let mut seen_gaps: HashSet<String> = HashSet::new();
    for mut gap in llm.data_gaps {
        let key = gap.center_name.trim().to_ascii_lowercase();
        let Some(&center_m) = metrics_by_name.get(&key) else {
            continue;
        };
        if !gap_center_names.contains(&key) || !seen_gaps.insert(key) {
            continue;
        }
        gap.center_name = center_m.center_name.clone();
        let missing_pct = round1(100.0 - center_m.data_completeness_pct);
        if !gap.missing_metric.contains('%') {
            gap.missing_metric = format!(
                "Endline Reading Scores ({:.1}% missing / {:.1}% complete)",
                missing_pct, center_m.data_completeness_pct
            );
        }
        verified_gaps.push(gap);
    }

    for fb_gap in fallback.data_gaps {
        let key = fb_gap.center_name.to_ascii_lowercase();
        if !seen_gaps.contains(&key) {
            verified_gaps.push(fb_gap);
        }
    }

    let executive_summary = if llm.executive_summary.trim().is_empty() {
        fallback.executive_summary
    } else {
        llm.executive_summary
    };

    AnalysisFindings {
        executive_summary,
        decision_cards: verified_cards,
        data_gaps: verified_gaps,
    }
}

pub fn verify_and_sanitize_ask(
    raw: RawAskOutput,
    run: &AnalysisRun,
    question: &str,
) -> AskResponse {
    let q_lower = question.to_ascii_lowercase();
    let mentioned_gap_center = run.deterministic_metrics.iter().find(|m| {
        m.has_flag(RuleFlag::DataGap) && q_lower.contains(&m.center_name.to_ascii_lowercase())
    });

    let mut citations = raw.citations;
    citations.retain(|c| {
        if c.source.eq_ignore_ascii_case("WhatsApp") {
            let trimmed = c.detail.trim().trim_matches('"');
            !trimmed.is_empty() && quote_exists_verbatim(trimmed, &run.whatsapp_messages)
        } else {
            !c.detail.trim().is_empty()
        }
    });

    if let Some(gap_center) = mentioned_gap_center {
        let missing_pct = round1(100.0 - gap_center.data_completeness_pct);
        let ans_lower = raw.answer.to_ascii_lowercase();
        let already_refuses = raw.refused_due_to_data_gap
            && (ans_lower.contains("cannot")
                || ans_lower.contains("missing")
                || ans_lower.contains("incomplete"));

        let answer = if already_refuses {
            raw.answer
        } else {
            format!(
                "I cannot confirm {}'s reading progress because {:.1}% of endline assessments are still missing (completeness: {:.1}%). Please complete pending assessments before reporting results.",
                gap_center.center_name, missing_pct, gap_center.data_completeness_pct
            )
        };

        if citations.is_empty() {
            citations.push(AskCitation {
                source: "CSV".into(),
                date: None,
                sender: None,
                detail: format!(
                    "{} completeness: {:.1}% ({:.1}% missing)",
                    gap_center.center_name, gap_center.data_completeness_pct, missing_pct
                ),
            });
            if let Some(msg) = run.whatsapp_messages.iter().rev().find(|m| {
                m.center_mentioned
                    .as_ref()
                    .map(|c| c.eq_ignore_ascii_case(&gap_center.center_name))
                    .unwrap_or(false)
            }) {
                citations.push(AskCitation {
                    source: "WhatsApp".into(),
                    date: Some(msg.date.clone()),
                    sender: Some(msg.sender.clone()),
                    detail: msg.message.clone(),
                });
            }
        }

        return AskResponse {
            run_id: run.run_id.clone(),
            answer,
            citations,
            refused_due_to_data_gap: true,
        };
    }

    AskResponse {
        run_id: run.run_id.clone(),
        answer: raw.answer,
        citations,
        refused_due_to_data_gap: raw.refused_due_to_data_gap,
    }
}

fn quote_exists_verbatim(quote: &str, messages: &[WhatsAppMessage]) -> bool {
    messages.iter().any(|m| m.message.contains(quote))
}

fn expected_category(m: &CenterMetrics) -> DecisionCategory {
    if m.has_flag(RuleFlag::DivergenceRisk) {
        DecisionCategory::CriticalDivergence
    } else if m.has_flag(RuleFlag::DropoffRisk) {
        DecisionCategory::WatchDropoff
    } else if m.has_flag(RuleFlag::PositiveOutlier) {
        DecisionCategory::BrightSpot
    } else {
        DecisionCategory::OnTrack
    }
}

fn canonical_verified_metrics(m: &CenterMetrics) -> Vec<String> {
    let mut out = vec![
        format!("Enrollment: {:+.1}%", m.enrollment_delta_pct),
        format!("Attendance: {:.1}%", m.attendance_rate_pct),
    ];
    if let Some(delta) = m.outcome_delta_pct {
        out.push(format!("Reading Score: {:+.1}%", delta));
    }
    if m.has_flag(RuleFlag::DropoffRisk) {
        out.push(format!("3-Wk Dropoff: {:.1}%", m.attendance_dropoff_pct));
    }
    out.push(format!("Data Completeness: {:.1}%", m.data_completeness_pct));
    out
}

pub fn deterministic_fallback_ask(run: &AnalysisRun, question: &str) -> AskResponse {
    let q_lower = question.to_ascii_lowercase();

    for m in &run.deterministic_metrics {
        if q_lower.contains(&m.center_name.to_ascii_lowercase()) {
            let mut citations = vec![AskCitation {
                source: "CSV".into(),
                date: None,
                sender: None,
                detail: format!(
                    "{}: Enrollment {:+.1}%, Attendance {:.1}%, Completeness {:.1}%",
                    m.center_name,
                    m.enrollment_delta_pct,
                    m.attendance_rate_pct,
                    m.data_completeness_pct
                ),
            }];
            if let Some(msg) = run.whatsapp_messages.iter().rev().find(|msg| {
                msg.center_mentioned
                    .as_ref()
                    .map(|c| c.eq_ignore_ascii_case(&m.center_name))
                    .unwrap_or(false)
            }) {
                citations.push(AskCitation {
                    source: "WhatsApp".into(),
                    date: Some(msg.date.clone()),
                    sender: Some(msg.sender.clone()),
                    detail: msg.message.clone(),
                });
            }

            if m.has_flag(RuleFlag::DataGap) {
                let missing_pct = round1(100.0 - m.data_completeness_pct);
                return AskResponse {
                    run_id: run.run_id.clone(),
                    answer: format!(
                        "I cannot confirm {}'s reading progress because {:.1}% of endline assessments are still missing (completeness: {:.1}%).",
                        m.center_name, missing_pct, m.data_completeness_pct
                    ),
                    citations,
                    refused_due_to_data_gap: true,
                };
            }

            let card = run
                .findings
                .decision_cards
                .iter()
                .find(|c| c.center_name.eq_ignore_ascii_case(&m.center_name));
            let answer = match card {
                Some(c) => format!("{}: {} Next step: {}", c.center_name, c.headline, c.recommended_action),
                None => format!(
                    "{} has {:.1}% attendance and {:+.1}% reading score change.",
                    m.center_name,
                    m.attendance_rate_pct,
                    m.outcome_delta_pct.unwrap_or(0.0)
                ),
            };
            return AskResponse {
                run_id: run.run_id.clone(),
                answer,
                citations,
                refused_due_to_data_gap: false,
            };
        }
    }

    let priority_card = run.findings.decision_cards.first();
    let answer = match priority_card {
        Some(c) => format!(
            "Prioritize {} first ({}): {}. Recommended action: {}",
            c.center_name,
            c.category.label(),
            c.headline,
            c.recommended_action
        ),
        None => run.findings.executive_summary.clone(),
    };

    AskResponse {
        run_id: run.run_id.clone(),
        answer,
        citations: vec![],
        refused_due_to_data_gap: false,
    }
}
