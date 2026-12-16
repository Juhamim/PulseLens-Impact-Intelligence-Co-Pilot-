use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnalyzeRequest {
    pub ngo_name: String,
    pub csv_data: String,
    pub whatsapp_notes: String,
    #[serde(default)]
    pub use_sample: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AskRequest {
    pub run_id: String,
    pub question: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AskCitation {
    pub source: String,
    pub date: Option<String>,
    pub sender: Option<String>,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AskResponse {
    pub run_id: String,
    pub answer: String,
    #[serde(default)]
    pub citations: Vec<AskCitation>,
    #[serde(default)]
    pub refused_due_to_data_gap: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RuleFlag {
    DataGap,
    DivergenceRisk,
    DropoffRisk,
    PositiveOutlier,
}

impl RuleFlag {
    pub fn as_str(&self) -> &'static str {
        match self {
            RuleFlag::DataGap => "DATA_GAP",
            RuleFlag::DivergenceRisk => "DIVERGENCE_RISK",
            RuleFlag::DropoffRisk => "DROPOFF_RISK",
            RuleFlag::PositiveOutlier => "POSITIVE_OUTLIER",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WeeklyPoint {
    pub week: u32,
    pub sessions_held: u32,
    pub enrolled_students: u32,
    pub avg_attendance: f64,
    pub attendance_rate_pct: f64,
    pub baseline_reading_score: f64,
    pub endline_reading_score: Option<f64>,
    pub assessments_completed: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CenterMetrics {
    pub center_id: String,
    pub center_name: String,
    pub enrolled_students_latest: u32,
    pub enrolled_students_early_avg: f64,
    pub enrolled_students_late_avg: f64,
    pub sessions_held_total: u32,
    pub sessions_expected_total: u32,
    pub enrollment_delta_pct: f64,
    pub attendance_rate_pct: f64,
    pub attendance_dropoff_pct: f64,
    pub baseline_reading_avg: f64,
    pub endline_reading_latest: Option<f64>,
    /// Suppressed (`None`) whenever `RuleFlag::DataGap` is present so unverified impact is never claimed.
    pub outcome_delta_pct: Option<f64>,
    pub data_completeness_pct: f64,
    pub null_endline_pct: f64,
    pub missing_whatsapp_weeks: Vec<u32>,
    pub weekly_series: Vec<WeeklyPoint>,
    pub flags: Vec<RuleFlag>,
}

impl CenterMetrics {
    pub fn has_flag(&self, flag: RuleFlag) -> bool {
        self.flags.contains(&flag)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WhatsAppMessage {
    pub date: String,
    pub time: String,
    pub sender: String,
    pub center_mentioned: Option<String>,
    pub week_index: Option<u32>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProgramSummary {
    pub active_centers: usize,
    pub total_reach: u32,
    pub verified_outcome_trend_pct: Option<f64>,
    pub data_health_score_pct: f64,
    pub flagged_gap_centers: usize,
    pub missing_whatsapp_updates_count: usize,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DecisionCategory {
    CriticalDivergence,
    WatchDropoff,
    BrightSpot,
    OnTrack,
}

impl DecisionCategory {
    pub fn label(&self) -> &'static str {
        match self {
            DecisionCategory::CriticalDivergence => "Critical Alert",
            DecisionCategory::WatchDropoff => "Watch Alert",
            DecisionCategory::BrightSpot => "Bright Spot",
            DecisionCategory::OnTrack => "On Track",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConfidenceLevel {
    High,
    Medium,
    InsufficientData,
}

impl ConfidenceLevel {
    pub fn label(&self) -> &'static str {
        match self {
            ConfidenceLevel::High => "High Confidence",
            ConfidenceLevel::Medium => "Medium Confidence",
            ConfidenceLevel::InsufficientData => "Insufficient Data",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FieldEvidence {
    pub date: String,
    pub sender: String,
    pub quote: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DecisionCard {
    pub center_name: String,
    pub category: DecisionCategory,
    pub headline: String,
    #[serde(default)]
    pub verified_metrics: Vec<String>,
    #[serde(default)]
    pub field_evidence: Vec<FieldEvidence>,
    pub recommended_action: String,
    pub confidence: ConfidenceLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DataGap {
    pub center_name: String,
    pub missing_metric: String,
    pub impact_on_analysis: String,
    pub next_step: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnalysisFindings {
    pub executive_summary: String,
    #[serde(default)]
    pub decision_cards: Vec<DecisionCard>,
    #[serde(default)]
    pub data_gaps: Vec<DataGap>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChatTurn {
    pub question: String,
    pub answer: String,
    #[serde(default)]
    pub citations: Vec<AskCitation>,
    #[serde(default)]
    pub refused_due_to_data_gap: bool,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnalysisRun {
    pub run_id: String,
    pub created_at: String,
    pub ngo_name: String,
    pub s3_csv_key: Option<String>,
    pub summary: ProgramSummary,
    pub deterministic_metrics: Vec<CenterMetrics>,
    pub whatsapp_messages: Vec<WhatsAppMessage>,
    pub findings: AnalysisFindings,
    #[serde(default)]
    pub chat_history: Vec<ChatTurn>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HealthResponse {
    pub status: String,
    pub mode: String,
    pub llm_configured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApiErrorBody {
    pub error: String,
    pub code: String,
}
