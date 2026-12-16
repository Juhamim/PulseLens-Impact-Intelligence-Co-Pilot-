use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

use chrono::{Datelike, Duration, NaiveDate};
use regex::Regex;
use shared::{
    AnalysisFindings, CenterMetrics, ConfidenceLevel, DataGap, DecisionCard, DecisionCategory,
    FieldEvidence, ProgramSummary, RuleFlag, WeeklyPoint, WhatsAppMessage,
};
use thiserror::Error;

pub const MAX_CSV_ROWS: usize = 10_000;
pub const MAX_WHATSAPP_LINES: usize = 20_000;
const DATA_GAP_COMPLETENESS_THRESHOLD_PCT: f64 = 75.0;
const DATA_GAP_MIN_ENROLLED: u32 = 10;
const DIVERGENCE_ENROLLMENT_MIN_PCT: f64 = 15.0;
const DIVERGENCE_OUTCOME_MAX_PCT: f64 = 0.0;
const DROPOFF_ATTENDANCE_THRESHOLD_PCT: f64 = -20.0;
const BRIGHT_SPOT_OUTCOME_MIN_PCT: f64 = 30.0;
const BRIGHT_SPOT_COMPLETENESS_MIN_PCT: f64 = 80.0;

#[derive(Debug, Error)]
pub enum AnalyzerError {
    #[error("CSV input is empty or missing required header columns: {0}")]
    InvalidCsvSchema(String),
    #[error("CSV parsing failed at row {row}: {detail}")]
    CsvParseError { row: usize, detail: String },
    #[error("CSV exceeds maximum allowed {MAX_CSV_ROWS} rows")]
    CsvTooLarge,
    #[error("WhatsApp log exceeds maximum allowed {MAX_WHATSAPP_LINES} lines")]
    WhatsAppTooLarge,
    #[error("No valid center rows found in CSV")]
    NoCenterData,
}

#[derive(Debug, Clone)]
pub struct DeterministicOutput {
    pub summary: ProgramSummary,
    pub center_metrics: Vec<CenterMetrics>,
    pub whatsapp_messages: Vec<WhatsAppMessage>,
}

#[derive(Debug, Clone)]
struct CsvRowRaw {
    center_id: String,
    center_name: String,
    week: u32,
    sessions_held: u32,
    enrolled_students: u32,
    avg_attendance: f64,
    baseline_reading_score: f64,
    endline_reading_score: Option<f64>,
    assessments_completed: u32,
}

pub fn analyze_inputs(
    csv_data: &str,
    whatsapp_notes: &str,
) -> Result<DeterministicOutput, AnalyzerError> {
    let rows = parse_csv_rows(csv_data)?;
    if rows.is_empty() {
        return Err(AnalyzerError::NoCenterData);
    }

    // Group rows deterministically by center_name (preserving center_id sort)
    let mut grouped: BTreeMap<String, Vec<CsvRowRaw>> = BTreeMap::new();
    for row in rows {
        grouped
            .entry(row.center_name.clone())
            .or_default()
            .push(row);
    }

    let center_names: Vec<String> = grouped.keys().cloned().collect();
    let max_week = grouped
        .values()
        .flat_map(|v| v.iter().map(|r| r.week))
        .max()
        .unwrap_or(8);

    let whatsapp_messages = parse_whatsapp_notes(whatsapp_notes, &center_names, max_week)?;

    let mut center_metrics = Vec::with_capacity(grouped.len());
    for (_name, mut center_rows) in grouped {
        center_rows.sort_by_key(|r| r.week);
        let metrics = compute_center_metrics(&center_rows, &whatsapp_messages, max_week);
        center_metrics.push(metrics);
    }

    // Sort by center_id so ordering is stable across runs
    center_metrics.sort_by(|a, b| a.center_id.cmp(&b.center_id));

    let summary = compute_program_summary(&center_metrics);

    Ok(DeterministicOutput {
        summary,
        center_metrics,
        whatsapp_messages,
    })
}

fn parse_csv_rows(csv_data: &str) -> Result<Vec<CsvRowRaw>, AnalyzerError> {
    let trimmed = csv_data.trim();
    if trimmed.is_empty() {
        return Err(AnalyzerError::InvalidCsvSchema(
            "CSV payload is empty".into(),
        ));
    }

    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .flexible(false)
        .from_reader(trimmed.as_bytes());

    let headers = reader
        .headers()
        .map_err(|e| AnalyzerError::InvalidCsvSchema(e.to_string()))?
        .clone();

    let required = [
        "center_id",
        "center_name",
        "week",
        "sessions_held",
        "enrolled_students",
        "avg_attendance",
        "baseline_reading_score",
        "endline_reading_score",
        "assessments_completed",
    ];

    let mut col_idx: HashMap<&str, usize> = HashMap::new();
    for req in required {
        let pos = headers
            .iter()
            .position(|h| h.eq_ignore_ascii_case(req))
            .ok_or_else(|| {
                AnalyzerError::InvalidCsvSchema(format!("missing column '{req}'"))
            })?;
        col_idx.insert(req, pos);
    }

    let mut parsed = Vec::new();
    for (idx, record_res) in reader.records().enumerate() {
        if idx >= MAX_CSV_ROWS {
            return Err(AnalyzerError::CsvTooLarge);
        }
        let row_num = idx + 2;
        let rec = record_res.map_err(|e| AnalyzerError::CsvParseError {
            row: row_num,
            detail: e.to_string(),
        })?;

        let get_str = |col: &str| -> Result<String, AnalyzerError> {
            let i = col_idx[col];
            rec.get(i)
                .map(|s| s.trim().to_string())
                .ok_or_else(|| AnalyzerError::CsvParseError {
                    row: row_num,
                    detail: format!("missing value for {col}"),
                })
        };

        let center_id = get_str("center_id")?;
        let center_name = get_str("center_name")?;
        if center_id.is_empty() || center_name.is_empty() {
            return Err(AnalyzerError::CsvParseError {
                row: row_num,
                detail: "center_id and center_name cannot be empty".into(),
            });
        }

        let week = parse_u32(&get_str("week")?, row_num, "week")?;
        let sessions_held = parse_u32(&get_str("sessions_held")?, row_num, "sessions_held")?;
        let enrolled_students =
            parse_u32(&get_str("enrolled_students")?, row_num, "enrolled_students")?;
        let avg_attendance = parse_f64(&get_str("avg_attendance")?, row_num, "avg_attendance")?;
        let baseline_reading_score = parse_f64(
            &get_str("baseline_reading_score")?,
            row_num,
            "baseline_reading_score",
        )?;
        let endline_raw = get_str("endline_reading_score")?;
        let endline_reading_score = if is_null_marker(&endline_raw) {
            None
        } else {
            Some(parse_f64(&endline_raw, row_num, "endline_reading_score")?)
        };
        let assessments_raw = get_str("assessments_completed")?;
        let assessments_completed = if is_null_marker(&assessments_raw) {
            0
        } else {
            parse_u32(&assessments_raw, row_num, "assessments_completed")?
        };

        if avg_attendance < 0.0 || baseline_reading_score < 0.0 {
            return Err(AnalyzerError::CsvParseError {
                row: row_num,
                detail: "negative attendance or reading score is invalid".into(),
            });
        }
        if let Some(endline) = endline_reading_score
            && endline < 0.0
        {
            return Err(AnalyzerError::CsvParseError {
                row: row_num,
                detail: "negative endline_reading_score is invalid".into(),
            });
        }

        parsed.push(CsvRowRaw {
            center_id,
            center_name,
            week,
            sessions_held,
            enrolled_students,
            avg_attendance,
            baseline_reading_score,
            endline_reading_score,
            assessments_completed,
        });
    }

    Ok(parsed)
}

fn is_null_marker(val: &str) -> bool {
    let lower = val.trim().to_ascii_lowercase();
    lower.is_empty() || matches!(lower.as_str(), "null" | "na" | "n/a" | "nan" | "-")
}

fn parse_u32(val: &str, row: usize, field: &str) -> Result<u32, AnalyzerError> {
    val.trim()
        .parse::<u32>()
        .map_err(|e| AnalyzerError::CsvParseError {
            row,
            detail: format!("invalid integer in {field} ('{val}'): {e}"),
        })
}

fn parse_f64(val: &str, row: usize, field: &str) -> Result<f64, AnalyzerError> {
    let num = val
        .trim()
        .parse::<f64>()
        .map_err(|e| AnalyzerError::CsvParseError {
            row,
            detail: format!("invalid number in {field} ('{val}'): {e}"),
        })?;
    if !num.is_finite() {
        return Err(AnalyzerError::CsvParseError {
            row,
            detail: format!("non-finite number in {field}"),
        });
    }
    Ok(num)
}

fn whatsapp_line_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"^\[(\d{1,2})/(\d{1,2})/(\d{2,4}),\s*(\d{1,2}:\d{2}(?::\d{2})?(?:\s*[APMapm]{2})?)\]\s*([^:]+):\s*(.*)$",
        )
        .expect("WhatsApp regex must compile")
    })
}

pub fn parse_whatsapp_notes(
    raw: &str,
    known_centers: &[String],
    max_week: u32,
) -> Result<Vec<WhatsAppMessage>, AnalyzerError> {
    let re = whatsapp_line_regex();
    let mut messages: Vec<WhatsAppMessage> = Vec::new();
    let mut parsed_dates: Vec<Option<NaiveDate>> = Vec::new();

    for (idx, line) in raw.lines().enumerate() {
        if idx >= MAX_WHATSAPP_LINES {
            return Err(AnalyzerError::WhatsAppTooLarge);
        }
        let clean = line.trim_end();
        if clean.trim().is_empty() {
            continue;
        }
        if let Some(caps) = re.captures(clean) {
            let day: u32 = caps[1].parse().unwrap_or(1);
            let month: u32 = caps[2].parse().unwrap_or(1);
            let year_raw: i32 = caps[3].parse().unwrap_or(2026);
            let year = if year_raw < 100 {
                2000 + year_raw
            } else {
                year_raw
            };
            let time = caps[4].trim().to_string();
            let sender = caps[5].trim().to_string();
            let msg_body = caps[6].trim().to_string();

            let naive_date = NaiveDate::from_ymd_opt(year, month, day);
            let date_iso = match naive_date {
                Some(d) => d.format("%Y-%m-%d").to_string(),
                None => format!("{year:04}-{month:02}-{day:02}"),
            };

            let center_mentioned = detect_center_in_text(&msg_body, known_centers);
            messages.push(WhatsAppMessage {
                date: date_iso,
                time,
                sender,
                center_mentioned,
                week_index: None,
                message: msg_body,
            });
            parsed_dates.push(naive_date);
        } else if let Some(last) = messages.last_mut() {
            last.message.push('\n');
            last.message.push_str(clean.trim());
            if last.center_mentioned.is_none() {
                last.center_mentioned = detect_center_in_text(&last.message, known_centers);
            }
        }
    }

    // If a facilitator consistently posts about a single center, infer un-labeled follow-ups from that sender
    let mut sender_centers: HashMap<String, HashSet<String>> = HashMap::new();
    for msg in &messages {
        if let Some(ref c) = msg.center_mentioned {
            sender_centers
                .entry(msg.sender.clone())
                .or_default()
                .insert(c.clone());
        }
    }
    for msg in &mut messages {
        if msg.center_mentioned.is_none()
            && let Some(centers) = sender_centers.get(&msg.sender)
            && centers.len() == 1
        {
            msg.center_mentioned = centers.iter().next().cloned();
        }
    }

    // Map dates onto week indices (1..=max_week) aligned to the Monday of the earliest message week
    if let Some(min_date) = parsed_dates.iter().flatten().min().copied() {
        let monday_offset = i64::from(min_date.weekday().num_days_from_monday());
        let week_one_monday = min_date - Duration::days(monday_offset);
        for (msg, maybe_date) in messages.iter_mut().zip(parsed_dates.iter()) {
            if let Some(d) = maybe_date {
                let days = (*d - week_one_monday).num_days();
                if days >= 0 {
                    let wk = ((days / 7) + 1) as u32;
                    msg.week_index = Some(wk.min(max_week.max(1)));
                }
            }
        }
    }

    Ok(messages)
}

fn detect_center_in_text(text: &str, known_centers: &[String]) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    for center in known_centers {
        if lower.contains(&center.to_ascii_lowercase()) {
            return Some(center.clone());
        }
    }
    None
}

fn compute_center_metrics(
    rows: &[CsvRowRaw],
    messages: &[WhatsAppMessage],
    max_week: u32,
) -> CenterMetrics {
    let first = &rows[0];
    let latest = &rows[rows.len() - 1];
    let center_id = first.center_id.clone();
    let center_name = first.center_name.clone();

    let total_rows = rows.len();
    let split_week = (max_week / 2).max(1);

    let early_rows: Vec<&CsvRowRaw> = rows.iter().filter(|r| r.week <= split_week).collect();
    let late_rows: Vec<&CsvRowRaw> = rows.iter().filter(|r| r.week > split_week).collect();

    let enrolled_students_early_avg = if early_rows.is_empty() {
        first.enrolled_students as f64
    } else {
        early_rows.iter().map(|r| r.enrolled_students as f64).sum::<f64>()
            / early_rows.len() as f64
    };
    let enrolled_students_late_avg = if late_rows.is_empty() {
        latest.enrolled_students as f64
    } else {
        late_rows.iter().map(|r| r.enrolled_students as f64).sum::<f64>() / late_rows.len() as f64
    };

    let enrollment_delta_pct = if enrolled_students_early_avg > 0.0 {
        ((enrolled_students_late_avg - enrolled_students_early_avg) / enrolled_students_early_avg)
            * 100.0
    } else {
        0.0
    };

    let sum_enrolled: f64 = rows.iter().map(|r| r.enrolled_students as f64).sum();
    let sum_attendance: f64 = rows.iter().map(|r| r.avg_attendance).sum();
    let attendance_rate_pct = if sum_enrolled > 0.0 {
        (sum_attendance / sum_enrolled) * 100.0
    } else {
        0.0
    };

    let sessions_held_total: u32 = rows.iter().map(|r| r.sessions_held).sum();
    let max_sessions_per_week = rows.iter().map(|r| r.sessions_held).max().unwrap_or(0);
    let min_sessions_per_week = rows.iter().map(|r| r.sessions_held).min().unwrap_or(0);
    let sessions_expected_total = max_sessions_per_week * (total_rows as u32);
    let sessions_steady =
        sessions_held_total > 0 && (max_sessions_per_week - min_sessions_per_week) <= 1;

    // Last 3 weeks vs prior weeks attendance rate comparison
    let attendance_dropoff_pct = if rows.len() >= 4 {
        let split = rows.len() - 3;
        let prior = &rows[..split];
        let recent = &rows[split..];
        let prior_rate = mean_attendance_rate(prior);
        let recent_rate = mean_attendance_rate(recent);
        if prior_rate > 0.0 {
            ((recent_rate - prior_rate) / prior_rate) * 100.0
        } else {
            0.0
        }
    } else {
        0.0
    };

    let baseline_reading_avg =
        rows.iter().map(|r| r.baseline_reading_score).sum::<f64>() / total_rows as f64;
    let endline_reading_latest = latest.endline_reading_score;

    let null_endline_count = rows
        .iter()
        .filter(|r| r.endline_reading_score.is_none())
        .count();
    let null_endline_pct = (null_endline_count as f64 / total_rows as f64) * 100.0;

    let latest_completeness_pct = if latest.enrolled_students > 0 {
        ((latest.assessments_completed as f64 / latest.enrolled_students as f64) * 100.0)
            .clamp(0.0, 100.0)
    } else {
        0.0
    };

    let min_enrolled = rows.iter().map(|r| r.enrolled_students).min().unwrap_or(0);

    // Deterministic Rule Engine
    let mut flags = Vec::new();
    let has_data_gap = latest_completeness_pct < DATA_GAP_COMPLETENESS_THRESHOLD_PCT
        || min_enrolled < DATA_GAP_MIN_ENROLLED
        || endline_reading_latest.is_none();

    if has_data_gap {
        flags.push(RuleFlag::DataGap);
    }

    let outcome_delta_pct = if has_data_gap {
        None
    } else if let Some(endline) = endline_reading_latest
        && baseline_reading_avg > 0.0
    {
        Some(((endline - baseline_reading_avg) / baseline_reading_avg) * 100.0)
    } else {
        None
    };

    if let Some(outcome_delta) = outcome_delta_pct {
        if enrollment_delta_pct >= DIVERGENCE_ENROLLMENT_MIN_PCT
            && outcome_delta <= DIVERGENCE_OUTCOME_MAX_PCT
        {
            flags.push(RuleFlag::DivergenceRisk);
        }
        if outcome_delta >= BRIGHT_SPOT_OUTCOME_MIN_PCT
            && latest_completeness_pct >= BRIGHT_SPOT_COMPLETENESS_MIN_PCT
        {
            flags.push(RuleFlag::PositiveOutlier);
        }
    }

    if sessions_steady && attendance_dropoff_pct <= DROPOFF_ATTENDANCE_THRESHOLD_PCT {
        flags.push(RuleFlag::DropoffRisk);
    }

    let center_weeks_present: HashSet<u32> = messages
        .iter()
        .filter(|m| {
            m.center_mentioned
                .as_ref()
                .map(|c| c.eq_ignore_ascii_case(&center_name))
                .unwrap_or(false)
        })
        .filter_map(|m| m.week_index)
        .collect();

    let missing_whatsapp_weeks: Vec<u32> = rows
        .iter()
        .map(|r| r.week)
        .filter(|w| !center_weeks_present.contains(w))
        .collect();

    let weekly_series = rows
        .iter()
        .map(|r| WeeklyPoint {
            week: r.week,
            sessions_held: r.sessions_held,
            enrolled_students: r.enrolled_students,
            avg_attendance: r.avg_attendance,
            attendance_rate_pct: if r.enrolled_students > 0 {
                (r.avg_attendance / r.enrolled_students as f64) * 100.0
            } else {
                0.0
            },
            baseline_reading_score: r.baseline_reading_score,
            endline_reading_score: r.endline_reading_score,
            assessments_completed: r.assessments_completed,
        })
        .collect();

    CenterMetrics {
        center_id,
        center_name,
        enrolled_students_latest: latest.enrolled_students,
        enrolled_students_early_avg: round1(enrolled_students_early_avg),
        enrolled_students_late_avg: round1(enrolled_students_late_avg),
        sessions_held_total,
        sessions_expected_total,
        enrollment_delta_pct: round1(enrollment_delta_pct),
        attendance_rate_pct: round1(attendance_rate_pct),
        attendance_dropoff_pct: round1(attendance_dropoff_pct),
        baseline_reading_avg: round1(baseline_reading_avg),
        endline_reading_latest: endline_reading_latest.map(round1),
        outcome_delta_pct: outcome_delta_pct.map(round1),
        data_completeness_pct: round1(latest_completeness_pct),
        null_endline_pct: round1(null_endline_pct),
        missing_whatsapp_weeks,
        weekly_series,
        flags,
    }
}

fn mean_attendance_rate(rows: &[CsvRowRaw]) -> f64 {
    if rows.is_empty() {
        return 0.0;
    }
    let rates: f64 = rows
        .iter()
        .map(|r| {
            if r.enrolled_students > 0 {
                (r.avg_attendance / r.enrolled_students as f64) * 100.0
            } else {
                0.0
            }
        })
        .sum();
    rates / rows.len() as f64
}

fn compute_program_summary(metrics: &[CenterMetrics]) -> ProgramSummary {
    let active_centers = metrics.len();
    let total_reach: u32 = metrics.iter().map(|m| m.enrolled_students_latest).sum();
    let flagged_gap_centers = metrics
        .iter()
        .filter(|m| m.has_flag(RuleFlag::DataGap))
        .count();
    let verified_outcomes: Vec<f64> = metrics
        .iter()
        .filter(|m| !m.has_flag(RuleFlag::DataGap))
        .filter_map(|m| m.outcome_delta_pct)
        .collect();
    let verified_outcome_trend_pct = if verified_outcomes.is_empty() {
        None
    } else {
        Some(round1(
            verified_outcomes.iter().sum::<f64>() / verified_outcomes.len() as f64,
        ))
    };

    let weighted_assessed: f64 = metrics
        .iter()
        .map(|m| (m.data_completeness_pct / 100.0) * (m.enrolled_students_latest as f64))
        .sum();
    let data_health_score_pct = if total_reach > 0 {
        round1((weighted_assessed / total_reach as f64) * 100.0)
    } else {
        0.0
    };
    let missing_whatsapp_updates_count = metrics
        .iter()
        .map(|m| m.missing_whatsapp_weeks.len())
        .sum();

    ProgramSummary {
        active_centers,
        total_reach,
        verified_outcome_trend_pct,
        data_health_score_pct,
        flagged_gap_centers,
        missing_whatsapp_updates_count,
    }
}

/// Pure deterministic fallback findings when NVIDIA NIM is not configured (e.g., Phase 2 offline checks).
pub fn deterministic_fallback_findings(output: &DeterministicOutput) -> AnalysisFindings {
    let mut decision_cards = Vec::new();
    let mut data_gaps = Vec::new();

    for m in &output.center_metrics {
        let center_msgs: Vec<FieldEvidence> = output
            .whatsapp_messages
            .iter()
            .filter(|msg| {
                msg.center_mentioned
                    .as_ref()
                    .map(|c| c.eq_ignore_ascii_case(&m.center_name))
                    .unwrap_or(false)
            })
            .rev()
            .take(2)
            .map(|msg| FieldEvidence {
                date: msg.date.clone(),
                sender: msg.sender.clone(),
                quote: msg.message.clone(),
            })
            .collect();

        if m.has_flag(RuleFlag::DataGap) {
            let missing_pct = round1(100.0 - m.data_completeness_pct);
            let missing_metric = if m.enrolled_students_latest < DATA_GAP_MIN_ENROLLED {
                format!(
                    "Cohort below minimum sample size ({} students; completeness {:.1}%)",
                    m.enrolled_students_latest, m.data_completeness_pct
                )
            } else {
                format!(
                    "Endline Reading Scores ({:.1}% missing / {:.1}% complete)",
                    missing_pct, m.data_completeness_pct
                )
            };
            data_gaps.push(DataGap {
                center_name: m.center_name.clone(),
                missing_metric,
                impact_on_analysis: "Outcome progress cannot be verified; excluded from programme ranking and averages.".into(),
                next_step: format!(
                    "Follow up with {} facilitator to complete pending assessments before reporting impact.",
                    m.center_name
                ),
            });
            continue;
        }

        let (category, headline, recommended_action) = if m.has_flag(RuleFlag::DivergenceRisk) {
            (
                DecisionCategory::CriticalDivergence,
                format!(
                    "Reach grew {:+.1}%, but reading scores changed {:+.1}%",
                    m.enrollment_delta_pct,
                    m.outcome_delta_pct.unwrap_or(0.0)
                ),
                format!(
                    "Review batch capacity and learning materials at {} immediately.",
                    m.center_name
                ),
            )
        } else if m.has_flag(RuleFlag::DropoffRisk) {
            (
                DecisionCategory::WatchDropoff,
                format!(
                    "Sessions stayed at {}/{}, while late-term attendance fell {:.1}%",
                    m.sessions_held_total, m.sessions_expected_total, m.attendance_dropoff_pct
                ),
                format!(
                    "Investigate recent local attendance disruptions at {} and schedule catch-up sessions.",
                    m.center_name
                ),
            )
        } else if m.has_flag(RuleFlag::PositiveOutlier) {
            (
                DecisionCategory::BrightSpot,
                format!(
                    "Cohort of {} achieved {:+.1}% reading score improvement",
                    m.enrolled_students_latest,
                    m.outcome_delta_pct.unwrap_or(0.0)
                ),
                format!(
                    "Document effective classroom practices from {} to replicate across peer centers.",
                    m.center_name
                ),
            )
        } else {
            (
                DecisionCategory::OnTrack,
                format!(
                    "Healthy baseline with {:.1}% attendance and {:+.1}% reading gain",
                    m.attendance_rate_pct,
                    m.outcome_delta_pct.unwrap_or(0.0)
                ),
                format!(
                    "Maintain current cadence at {} and close any missing weekly WhatsApp notes.",
                    m.center_name
                ),
            )
        };

        let mut verified_metrics = vec![
            format!("Enrollment: {:+.1}%", m.enrollment_delta_pct),
            format!("Attendance: {:.1}%", m.attendance_rate_pct),
            format!("Data Completeness: {:.1}%", m.data_completeness_pct),
        ];
        if let Some(out) = m.outcome_delta_pct {
            verified_metrics.insert(1, format!("Reading Score: {:+.1}%", out));
        }

        decision_cards.push(DecisionCard {
            center_name: m.center_name.clone(),
            category,
            headline,
            verified_metrics,
            field_evidence: center_msgs,
            recommended_action,
            confidence: ConfidenceLevel::High,
        });
    }

    let summary_text = format!(
        "Analyzed {} centers covering {} students (Data Health: {:.1}%). {} center(s) verified without gaps; {} center(s) excluded due to DATA_GAP safeguards.",
        output.summary.active_centers,
        output.summary.total_reach,
        output.summary.data_health_score_pct,
        output.summary.active_centers - output.summary.flagged_gap_centers,
        output.summary.flagged_gap_centers
    );

    AnalysisFindings {
        executive_summary: summary_text,
        decision_cards,
        data_gaps,
    }
}

pub fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
