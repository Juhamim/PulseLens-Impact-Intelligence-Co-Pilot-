use crate::models::*;

pub const SAMPLE_NGO_NAME: &str = "Udaan Literacy Foundation";
pub const SAMPLE_METRICS_CSV: &str = include_str!("../../../sample_data/udaan_metrics.csv");
pub const SAMPLE_WHATSAPP_TXT: &str = include_str!("../../../sample_data/udaan_whatsapp.txt");

pub fn sample_suggested_questions() -> &'static [&'static str] {
    &[
        "Why is Kothrud struggling?",
        "Can we report Baner's results to funders?",
        "What is Wakad doing differently?",
        "Which center should I visit first this Friday and why?",
    ]
}

/// Deterministic Phase 1 preview fixture matching `udaan_metrics.csv` and `udaan_whatsapp.txt`.
pub fn sample_preview_run() -> AnalysisRun {
    let kothrud_series = vec![
        wk(1, 2, 32, 28.0, 50.0, Some(48.5), 30),
        wk(2, 2, 32, 28.0, 50.0, Some(47.5), 30),
        wk(3, 2, 32, 29.0, 50.0, Some(46.8), 30),
        wk(4, 2, 32, 28.0, 50.0, Some(46.0), 31),
        wk(5, 2, 42, 36.0, 50.0, Some(45.2), 40),
        wk(6, 2, 44, 37.0, 50.0, Some(44.5), 41),
        wk(7, 2, 44, 37.0, 50.0, Some(44.0), 42),
        wk(8, 2, 47, 39.0, 50.0, Some(44.0), 44),
    ];
    let hadapsar_series = vec![
        wk(1, 2, 30, 26.0, 48.0, Some(48.2), 27),
        wk(2, 2, 30, 25.0, 48.0, Some(48.4), 27),
        wk(3, 2, 30, 26.0, 48.0, Some(48.5), 26),
        wk(4, 2, 30, 25.0, 48.0, Some(48.8), 26),
        wk(5, 2, 30, 26.0, 48.0, Some(49.0), 26),
        wk(6, 2, 30, 16.0, 48.0, Some(49.0), 25),
        wk(7, 2, 30, 15.0, 48.0, Some(49.0), 25),
        wk(8, 2, 30, 14.0, 48.0, Some(49.0), 25),
    ];
    let baner_series = vec![
        wk(1, 2, 32, 26.0, 46.0, Some(47.5), 28),
        wk(2, 2, 32, 26.0, 46.0, Some(48.5), 28),
        wk(3, 2, 32, 27.0, 46.0, Some(49.5), 27),
        wk(4, 2, 32, 25.0, 46.0, None, 12),
        wk(5, 2, 32, 26.0, 46.0, None, 12),
        wk(6, 2, 32, 26.0, 46.0, None, 12),
        wk(7, 2, 32, 25.0, 46.0, None, 12),
        wk(8, 2, 32, 26.0, 46.0, None, 12),
    ];
    let wakad_series = vec![
        wk(1, 2, 22, 20.0, 40.0, Some(42.0), 20),
        wk(2, 2, 22, 20.0, 40.0, Some(44.5), 20),
        wk(3, 2, 22, 21.0, 40.0, Some(47.0), 21),
        wk(4, 2, 22, 20.0, 40.0, Some(49.5), 21),
        wk(5, 2, 22, 21.0, 40.0, Some(52.0), 21),
        wk(6, 2, 22, 21.0, 40.0, Some(54.0), 21),
        wk(7, 2, 22, 21.0, 40.0, Some(55.5), 21),
        wk(8, 2, 22, 20.0, 40.0, Some(56.8), 21),
    ];
    let shivajinagar_series = vec![
        wk(1, 2, 28, 24.0, 50.0, Some(51.5), 27),
        wk(2, 2, 28, 24.0, 50.0, Some(53.0), 27),
        wk(3, 2, 28, 24.0, 50.0, Some(54.0), 27),
        wk(4, 2, 28, 24.0, 50.0, Some(55.2), 27),
        wk(5, 2, 29, 25.0, 50.0, Some(56.5), 28),
        wk(6, 2, 29, 25.0, 50.0, Some(57.4), 28),
        wk(7, 2, 29, 25.0, 50.0, Some(58.2), 28),
        wk(8, 2, 29, 25.0, 50.0, Some(59.0), 28),
    ];

    let deterministic_metrics = vec![
        CenterMetrics {
            center_id: "CTR-01".into(),
            center_name: "Kothrud".into(),
            enrolled_students_latest: 47,
            enrolled_students_early_avg: 32.0,
            enrolled_students_late_avg: 44.25,
            sessions_held_total: 16,
            sessions_expected_total: 16,
            enrollment_delta_pct: 38.3,
            attendance_rate_pct: 85.9,
            attendance_dropoff_pct: -4.0,
            baseline_reading_avg: 50.0,
            endline_reading_latest: Some(44.0),
            outcome_delta_pct: Some(-12.0),
            data_completeness_pct: 93.6,
            null_endline_pct: 0.0,
            missing_whatsapp_weeks: vec![4, 7],
            weekly_series: kothrud_series,
            flags: vec![RuleFlag::DivergenceRisk],
        },
        CenterMetrics {
            center_id: "CTR-02".into(),
            center_name: "Hadapsar".into(),
            enrolled_students_latest: 30,
            enrolled_students_early_avg: 30.0,
            enrolled_students_late_avg: 30.0,
            sessions_held_total: 16,
            sessions_expected_total: 16,
            enrollment_delta_pct: 0.0,
            attendance_rate_pct: 72.1,
            attendance_dropoff_pct: -41.4,
            baseline_reading_avg: 48.0,
            endline_reading_latest: Some(49.0),
            outcome_delta_pct: Some(2.1),
            data_completeness_pct: 83.3,
            null_endline_pct: 0.0,
            missing_whatsapp_weeks: vec![4, 5],
            weekly_series: hadapsar_series,
            flags: vec![RuleFlag::DropoffRisk],
        },
        CenterMetrics {
            center_id: "CTR-03".into(),
            center_name: "Baner".into(),
            enrolled_students_latest: 32,
            enrolled_students_early_avg: 32.0,
            enrolled_students_late_avg: 32.0,
            sessions_held_total: 16,
            sessions_expected_total: 16,
            enrollment_delta_pct: 0.0,
            attendance_rate_pct: 80.9,
            attendance_dropoff_pct: -1.3,
            baseline_reading_avg: 46.0,
            endline_reading_latest: None,
            outcome_delta_pct: None,
            data_completeness_pct: 37.5,
            null_endline_pct: 62.5,
            missing_whatsapp_weeks: vec![3, 6, 7],
            weekly_series: baner_series,
            flags: vec![RuleFlag::DataGap],
        },
        CenterMetrics {
            center_id: "CTR-04".into(),
            center_name: "Wakad".into(),
            enrolled_students_latest: 22,
            enrolled_students_early_avg: 22.0,
            enrolled_students_late_avg: 22.0,
            sessions_held_total: 16,
            sessions_expected_total: 16,
            enrollment_delta_pct: 0.0,
            attendance_rate_pct: 93.2,
            attendance_dropoff_pct: 1.5,
            baseline_reading_avg: 40.0,
            endline_reading_latest: Some(56.8),
            outcome_delta_pct: Some(42.0),
            data_completeness_pct: 95.5,
            null_endline_pct: 0.0,
            missing_whatsapp_weeks: vec![3, 6, 8],
            weekly_series: wakad_series,
            flags: vec![RuleFlag::PositiveOutlier],
        },
        CenterMetrics {
            center_id: "CTR-05".into(),
            center_name: "Shivajinagar".into(),
            enrolled_students_latest: 29,
            enrolled_students_early_avg: 28.0,
            enrolled_students_late_avg: 29.0,
            sessions_held_total: 16,
            sessions_expected_total: 16,
            enrollment_delta_pct: 3.6,
            attendance_rate_pct: 86.0,
            attendance_dropoff_pct: 0.0,
            baseline_reading_avg: 50.0,
            endline_reading_latest: Some(59.0),
            outcome_delta_pct: Some(18.0),
            data_completeness_pct: 96.6,
            null_endline_pct: 0.0,
            missing_whatsapp_weeks: vec![2, 5],
            weekly_series: shivajinagar_series,
            flags: vec![],
        },
    ];

    let whatsapp_messages = vec![
        wa("2026-11-14", "17:40", "Rohan (Facilitator)", Some("Kothrud"), Some(8), "Kothrud Week 8: 44 kids showed up today, only 1 volunteer. Ran out of Level-2 workbooks."),
        wa("2026-10-31", "17:20", "Rohan (Facilitator)", Some("Kothrud"), Some(6), "Kothrud Week 6 now at 44 enrolled kids; second volunteer couldn't make it due to college exams."),
        wa("2026-10-30", "18:30", "Priya (Facilitator)", Some("Hadapsar"), Some(6), "Hadapsar Week 6: Heavy rain flooded lane near center; municipal school unit tests started."),
        wa("2026-11-13", "18:20", "Priya (Facilitator)", Some("Hadapsar"), Some(8), "Hadapsar Week 8 sessions held as planned, though only 14 kids reached the room after afternoon rain."),
        wa("2026-11-14", "18:05", "Sameer (Facilitator)", Some("Baner"), Some(8), "Baner Week 8: Haven't finished testing batch B yet, will send next week."),
        wa("2026-10-24", "18:00", "Meera (Facilitator)", Some("Wakad"), Some(5), "Wakad Week 5: Tried 15-min peer-reading pairs this month—shy kids are reading aloud now."),
        wa("2026-11-15", "17:50", "Ananya (Facilitator)", Some("Shivajinagar"), Some(8), "Shivajinagar Week 8: Regular week, all assessments logged."),
    ];

    let findings = AnalysisFindings {
        executive_summary: "Across 4 verifiable Pune centers (160 total enrolled students), Wakad (+42.0% reading score) and Shivajinagar (+18.0%) show strong learning gains, while Kothrud shows a sharp enrollment-outcome divergence (-12.0% reading score despite +38.3% growth) and Hadapsar saw a -41.4% late-term attendance drop. Baner is excluded from impact claims because 62.5% of endline reading scores are missing.".into(),
        decision_cards: vec![
            DecisionCard {
                center_name: "Kothrud".into(),
                category: DecisionCategory::CriticalDivergence,
                headline: "Reach grew 38.3%, but reading scores dropped 12.0%".into(),
                verified_metrics: vec![
                    "Enrollment: +38.3%".into(),
                    "Reading Score: -12.0%".into(),
                    "Data Completeness: 93.6%".into(),
                ],
                field_evidence: vec![
                    FieldEvidence {
                        date: "2026-11-14".into(),
                        sender: "Rohan (Facilitator)".into(),
                        quote: "Kothrud Week 8: 44 kids showed up today, only 1 volunteer. Ran out of Level-2 workbooks.".into(),
                    },
                    FieldEvidence {
                        date: "2026-10-31".into(),
                        sender: "Rohan (Facilitator)".into(),
                        quote: "Kothrud Week 6 now at 44 enrolled kids; second volunteer couldn't make it due to college exams.".into(),
                    },
                ],
                recommended_action: "Split Kothrud into two staggered reading batches, assign a second regular volunteer, and restock 25 Level-2 workbooks before Friday's session.".into(),
                confidence: ConfidenceLevel::High,
            },
            DecisionCard {
                center_name: "Hadapsar".into(),
                category: DecisionCategory::WatchDropoff,
                headline: "Sessions stayed at 16/16, but attendance fell 41.4% in Weeks 6–8".into(),
                verified_metrics: vec![
                    "Sessions Held: 16/16".into(),
                    "Weeks 6–8 Attendance: -41.4%".into(),
                    "Data Completeness: 83.3%".into(),
                ],
                field_evidence: vec![
                    FieldEvidence {
                        date: "2026-10-30".into(),
                        sender: "Priya (Facilitator)".into(),
                        quote: "Hadapsar Week 6: Heavy rain flooded lane near center; municipal school unit tests started.".into(),
                    },
                    FieldEvidence {
                        date: "2026-11-13".into(),
                        sender: "Priya (Facilitator)".into(),
                        quote: "Hadapsar Week 8 sessions held as planned, though only 14 kids reached the room after afternoon rain.".into(),
                    },
                ],
                recommended_action: "Coordinate post-exam catch-up sessions and verify alternate safe walking access or timing during afternoon rain days.".into(),
                confidence: ConfidenceLevel::High,
            },
            DecisionCard {
                center_name: "Wakad".into(),
                category: DecisionCategory::BrightSpot,
                headline: "Smallest cohort (22 students) achieved the highest reading gain (+42.0%)".into(),
                verified_metrics: vec![
                    "Cohort Size: 22".into(),
                    "Reading Score: +42.0%".into(),
                    "Data Completeness: 95.5%".into(),
                ],
                field_evidence: vec![FieldEvidence {
                    date: "2026-10-24".into(),
                    sender: "Meera (Facilitator)".into(),
                    quote: "Wakad Week 5: Tried 15-min peer-reading pairs this month—shy kids are reading aloud now.".into(),
                }],
                recommended_action: "Document Meera's 15-minute peer-reading pair format as a 1-page playbook and pilot it at Kothrud once volunteer capacity is restored.".into(),
                confidence: ConfidenceLevel::High,
            },
            DecisionCard {
                center_name: "Shivajinagar".into(),
                category: DecisionCategory::OnTrack,
                headline: "Healthy baseline with 86.0% attendance and +18.0% reading gains".into(),
                verified_metrics: vec![
                    "Attendance: 86.0%".into(),
                    "Reading Score: +18.0%".into(),
                    "Data Completeness: 96.6%".into(),
                ],
                field_evidence: vec![FieldEvidence {
                    date: "2026-11-15".into(),
                    sender: "Ananya (Facilitator)".into(),
                    quote: "Shivajinagar Week 8: Regular week, all assessments logged.".into(),
                }],
                recommended_action: "Maintain current batch cadence and capture missing Week 2 & Week 5 facilitator check-in logs in next monthly audit.".into(),
                confidence: ConfidenceLevel::High,
            },
        ],
        data_gaps: vec![DataGap {
            center_name: "Baner".into(),
            missing_metric: "Endline Reading Scores (62.5% missing / 37.5% complete)".into(),
            impact_on_analysis: "Outcome progress cannot be verified; Baner is excluded from programme impact averages and performance rankings.".into(),
            next_step: "Follow up with Sameer (Facilitator) to complete Batch B endline testing and upload missing Week 4–8 scores before reporting to funders.".into(),
        }],
    };

    AnalysisRun {
        run_id: "sample-udaan-preview".into(),
        created_at: "2026-11-15T18:30:00Z".into(),
        ngo_name: SAMPLE_NGO_NAME.into(),
        s3_csv_key: None,
        summary: ProgramSummary {
            active_centers: 5,
            total_reach: 160,
            verified_outcome_trend_pct: Some(12.5),
            data_health_score_pct: 81.3,
            flagged_gap_centers: 1,
            missing_whatsapp_updates_count: 12,
        },
        deterministic_metrics,
        whatsapp_messages,
        findings,
        chat_history: vec![],
    }
}

pub fn sample_preview_ask(run_id: &str, question: &str) -> AskResponse {
    let q = question.to_lowercase();
    if q.contains("baner") || q.contains("funder") || q.contains("report") {
        AskResponse {
            run_id: run_id.to_string(),
            answer: "I cannot confirm Baner's reading progress because 62.5% of endline assessments are still missing (only 12 of 32 enrolled students assessed; Weeks 4–8 endline rows are NULL). Do not report Baner outcome gains to funders until Sameer finishes Batch B testing.".into(),
            citations: vec![
                AskCitation {
                    source: "CSV".into(),
                    date: None,
                    sender: None,
                    detail: "Baner completeness: 37.5% (12/32 assessed); 62.5% endline scores NULL".into(),
                },
                AskCitation {
                    source: "WhatsApp".into(),
                    date: Some("2026-11-14".into()),
                    sender: Some("Sameer (Facilitator)".into()),
                    detail: "Baner Week 8: Haven't finished testing batch B yet, will send next week.".into(),
                },
            ],
            refused_due_to_data_gap: true,
        }
    } else if q.contains("wakad") {
        AskResponse {
            run_id: run_id.to_string(),
            answer: "Wakad achieved a +42.0% reading score jump (40.0 baseline to 56.8 endline) with a focused cohort of 22 students and 93.2% attendance. Facilitator Meera introduced 15-minute peer-reading pairs in Week 5, which helped shy students begin reading aloud.".into(),
            citations: vec![
                AskCitation {
                    source: "CSV".into(),
                    date: None,
                    sender: None,
                    detail: "Wakad: 22 students, +42.0% reading score, 95.5% completeness".into(),
                },
                AskCitation {
                    source: "WhatsApp".into(),
                    date: Some("2026-10-24".into()),
                    sender: Some("Meera (Facilitator)".into()),
                    detail: "Wakad Week 5: Tried 15-min peer-reading pairs this month—shy kids are reading aloud now.".into(),
                },
            ],
            refused_due_to_data_gap: false,
        }
    } else {
        AskResponse {
            run_id: run_id.to_string(),
            answer: "Prioritize Kothrud first this Friday: enrollment jumped +38.3% (32 to 44.25 average, 47 latest), while reading scores dropped -12.0% (50.0 to 44.0). Rohan noted 44 children attending with only 1 volunteer and depleted Level-2 workbooks. Second priority is Hadapsar (-41.4% attendance in Weeks 6–8 due to lane flooding and unit tests).".into(),
            citations: vec![
                AskCitation {
                    source: "CSV".into(),
                    date: None,
                    sender: None,
                    detail: "Kothrud: Enrollment +38.3%, Reading Score -12.0%, Completeness 93.6%".into(),
                },
                AskCitation {
                    source: "WhatsApp".into(),
                    date: Some("2026-11-14".into()),
                    sender: Some("Rohan (Facilitator)".into()),
                    detail: "Kothrud Week 8: 44 kids showed up today, only 1 volunteer. Ran out of Level-2 workbooks.".into(),
                },
            ],
            refused_due_to_data_gap: false,
        }
    }
}

fn wk(
    week: u32,
    sessions_held: u32,
    enrolled_students: u32,
    avg_attendance: f64,
    baseline_reading_score: f64,
    endline_reading_score: Option<f64>,
    assessments_completed: u32,
) -> WeeklyPoint {
    let attendance_rate_pct = if enrolled_students > 0 {
        (avg_attendance / enrolled_students as f64) * 100.0
    } else {
        0.0
    };
    WeeklyPoint {
        week,
        sessions_held,
        enrolled_students,
        avg_attendance,
        attendance_rate_pct,
        baseline_reading_score,
        endline_reading_score,
        assessments_completed,
    }
}

fn wa(
    date: &str,
    time: &str,
    sender: &str,
    center_mentioned: Option<&str>,
    week_index: Option<u32>,
    message: &str,
) -> WhatsAppMessage {
    WhatsAppMessage {
        date: date.to_string(),
        time: time.to_string(),
        sender: sender.to_string(),
        center_mentioned: center_mentioned.map(str::to_string),
        week_index,
        message: message.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_sample_csv_has_40_data_rows_and_valid_preview() {
        let line_count = SAMPLE_METRICS_CSV.trim().lines().count();
        assert_eq!(line_count, 41); // 1 header + 40 center-week rows
        let preview = sample_preview_run();
        assert_eq!(preview.deterministic_metrics.len(), 5);
        assert_eq!(preview.findings.data_gaps.len(), 1);
        assert_eq!(preview.findings.data_gaps[0].center_name, "Baner");
    }
}
