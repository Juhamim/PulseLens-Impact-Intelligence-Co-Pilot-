use leptos::prelude::*;
use shared::{
    AnalysisRun, CenterMetrics, ConfidenceLevel, DecisionCard, DecisionCategory, WhatsAppMessage,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CardFilter {
    All,
    NeedsAttention,
    BrightAndStable,
}

#[component]
pub fn DecisionCards(run: ReadSignal<Option<AnalysisRun>>) -> impl IntoView {
    let filter = RwSignal::new(CardFilter::All);

    view! {
        {move || run.get().map(|data| {
            let executive_summary = data.findings.executive_summary.clone();
            let cards = data.findings.decision_cards.clone();
            let metrics = data.deterministic_metrics.clone();
            let all_messages = data.whatsapp_messages.clone();
            let gap_centers = data.findings.data_gaps.clone();

            let attention_cards: Vec<DecisionCard> = cards
                .iter()
                .filter(|c| matches!(c.category, DecisionCategory::CriticalDivergence | DecisionCategory::WatchDropoff))
                .cloned()
                .collect();
            let positive_cards: Vec<DecisionCard> = cards
                .iter()
                .filter(|c| matches!(c.category, DecisionCategory::BrightSpot | DecisionCategory::OnTrack))
                .cloned()
                .collect();

            let attention_count = attention_cards.len();
            let positive_count = positive_cards.len();
            let total_count = cards.len();
            let current_filter = filter.get();

            let show_attention = (current_filter == CardFilter::All || current_filter == CardFilter::NeedsAttention)
                && !attention_cards.is_empty();
            let show_positive = (current_filter == CardFilter::All || current_filter == CardFilter::BrightAndStable)
                && !positive_cards.is_empty();
            let show_excluded = current_filter == CardFilter::All && !gap_centers.is_empty();
            let metrics_pos = metrics.clone();
            let all_messages_pos = all_messages.clone();

            view! {
                <section aria-label="Impact Intelligence Findings" class="space-y-6 fade-in">
                    {/* Executive Summary Banner */}
                    <div class="relative overflow-hidden rounded-2xl p-6 glass-panel border border-blue-200/60 bg-gradient-to-br from-blue-50/40 to-indigo-50/40 shadow-3d card-3d">
                        {/* Decorative quote mark */}
                        <div class="absolute top-0 right-0 w-24 h-24 bg-blue-100/30 rounded-full -translate-y-4 blur-2xl" aria-hidden="true"></div>
                        <div class="relative z-10 flex flex-col lg:flex-row lg:items-center gap-4">
                            <div class="flex items-center gap-3">
                                <div class="flex h-10 w-10 items-center justify-center rounded-2xl bg-gradient-to-br from-blue-600 to-blue-800 text-white shadow-glow-blue">
                                    <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round">
                                        <path d="M12 20h9" />
                                        <path d="M16.5 3.5a2.121 2.121 0 0 1 3 3L7 19l-4 1 1-4L16.5 3.5z" />
                                    </svg>
                                </div>
                                <div>
                                    <h2 class="text-base font-bold uppercase tracking-wider text-blue-900">
                                        "Executive Programme Summary"
                                    </h2>
                                    <span class="inline-flex items-center gap-1.5 rounded-full border border-blue-200 bg-blue-50 px-2.5 py-0.5 text-[10px] font-bold text-blue-800 shadow-sm">
                                        <span class="live-dot" aria-hidden="true"></span>
                                        "Deterministic · Verbatim"
                                    </span>
                                </div>
                            </div>
                            <p class="text-sm leading-relaxed text-slate-700/90 lg:max-w-2xl">
                                {executive_summary}
                            </p>
                        </div>
                    </div>

                    {/* Priority Filter Tabs */}
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div class="inline-flex rounded-xl border border-slate-200 bg-white/60 backdrop-blur p-1 shadow-2xs" role="tablist" aria-label="Filter decision cards">
                            <button
                                type="button"
                                role="tab"
                                aria-selected=move || filter.get() == CardFilter::All
                                on:click=move |_| filter.set(CardFilter::All)
                                class=move || tab_class(filter.get() == CardFilter::All)
                            >
                                {format!("All Verified ({total_count})")}
                            </button>
                            <button
                                type="button"
                                role="tab"
                                aria-selected=move || filter.get() == CardFilter::NeedsAttention
                                on:click=move |_| filter.set(CardFilter::NeedsAttention)
                                class=move || tab_class(filter.get() == CardFilter::NeedsAttention)
                            >
                                {format!("Needs Attention ({attention_count})")}
                            </button>
                            <button
                                type="button"
                                role="tab"
                                aria-selected=move || filter.get() == CardFilter::BrightAndStable
                                on:click=move |_| filter.set(CardFilter::BrightAndStable)
                                class=move || tab_class(filter.get() == CardFilter::BrightAndStable)
                            >
                                {format!("Bright Spots & On Track ({positive_count})")}
                            </button>
                        </div>
                    </div>

                    {/* Needs Attention Group */}
                    {show_attention.then(|| view! {
                        <div class="space-y-4">
                            <h3 class="flex items-center gap-2 text-xs font-bold uppercase tracking-wider text-red-700">
                                <span class="h-2 w-2 rounded-full bg-red-600 shadow-glow-red" aria-hidden="true"></span>
                                "Needs Attention"
                            </h3>
                            <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-1">
                                {attention_cards.iter().map(|card| {
                                    let center_metrics = metrics
                                        .iter()
                                        .find(|m| m.center_name.eq_ignore_ascii_case(&card.center_name))
                                        .cloned();
                                    let center_msgs = filter_center_messages(&all_messages, &card.center_name);
                                    view! {
                                        <CenterDecisionCard
                                            card=card.clone()
                                            metrics=center_metrics
                                            center_messages=center_msgs
                                        />
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    })}

                    {/* Bright Spots & On Track Group */}
                    {show_positive.then(|| view! {
                        <div class="space-y-4">
                            <h3 class="flex items-center gap-2 text-xs font-bold uppercase tracking-wider text-emerald-700">
                                <span class="h-2 w-2 rounded-full bg-emerald-600 shadow-glow-emerald" aria-hidden="true"></span>
                                "Bright Spots & On Track"
                            </h3>
                            <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-1">
                                {positive_cards.iter().map(|card| {
                                    let center_metrics = metrics_pos
                                        .iter()
                                        .find(|m| m.center_name.eq_ignore_ascii_case(&card.center_name))
                                        .cloned();
                                    let center_msgs = filter_center_messages(&all_messages_pos, &card.center_name);
                                    view! {
                                        <CenterDecisionCard
                                            card=card.clone()
                                            metrics=center_metrics
                                            center_messages=center_msgs
                                        />
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    })}

                    {/* Explicit Excluded Centers Summary */}
                    {show_excluded.then(|| view! {
                        <div class="rounded-xl border border-dashed border-amber-300 bg-gradient-to-r from-amber-50/60 to-amber-100/40 p-5 shadow-3d card-3d">
                            <div class="flex items-center gap-3 mb-4">
                                <svg class="h-5 w-5 text-amber-600" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                                    <circle cx="12" cy="12" r="10" />
                                    <line x1="12" y1="8" x2="12" y2="12" />
                                    <line x1="12" y1="16" x2="12.01" y2="16" />
                                </svg>
                                <h3 class="text-base font-bold uppercase tracking-wider text-amber-800">
                                    "Excluded from Impact Ranking (DATA_GAP)"
                                </h3>
                            </div>
                            <p class="text-sm text-slate-700 mb-4">
                                "These centres are excluded from all impact claims and performance rankings until assessment data meets the >=75% completeness threshold."
                            </p>
                            <div class="space-y-3">
                                {gap_centers.into_iter().map(|gap| {
                                    view! {
                                        <div class="flex items-center justify-between gap-3 rounded-lg border border-amber-200 bg-white p-3.5 shadow-2xs">
                                            <div>
                                                <span class="text-sm font-bold text-slate-900">{gap.center_name}</span>
                                                <p class="tabular-nums text-xs text-amber-600 mt-0.5">{gap.missing_metric}</p>
                                            </div>
                                            <span class="badge-3d bg-amber-50 text-amber-900 border-amber-200/60">
                                                "DATA_GAP"
                                            </span>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    })}
                </section>
            }
        })}
    }
}

#[component]
fn CenterDecisionCard(
    card: DecisionCard,
    metrics: Option<CenterMetrics>,
    center_messages: Vec<WhatsAppMessage>,
) -> impl IntoView {
    let show_raw = RwSignal::new(false);

    let (border_cls, badge_cls, icon_cls, _tone_gradient, tone_bg, _tone_text, tone_shadow) = match card.category {
        DecisionCategory::CriticalDivergence => (
            "border-l-4 border-l-red-600 border-slate-200",
            "bg-red-50 text-red-800 ring-red-200 shadow-glow-red-lg",
            "text-red-600",
            "from-red-400 to-red-600",
            "bg-red-50",
            "text-red-700",
            "shadow-glow-red",
        ),
        DecisionCategory::WatchDropoff => (
            "border-l-4 border-l-amber-600 border-slate-200",
            "bg-amber-50 text-amber-900 ring-amber-200 shadow-glow-amber-lg",
            "text-amber-600",
            "from-amber-400 to-amber-600",
            "bg-amber-50",
            "text-amber-700",
            "shadow-glow-amber",
        ),
        DecisionCategory::BrightSpot => (
            "border-l-4 border-l-emerald-600 border-slate-200",
            "bg-emerald-50 text-emerald-800 ring-emerald-200 shadow-glow-emerald-lg",
            "text-emerald-600",
            "from-emerald-400 to-emerald-600",
            "bg-emerald-50",
            "text-emerald-700",
            "shadow-glow-emerald",
        ),
        DecisionCategory::OnTrack => (
            "border-l-4 border-l-blue-700 border-slate-200",
            "bg-blue-50 text-blue-800 ring-blue-200 shadow-glow-blue-lg",
            "text-blue-700",
            "from-blue-400 to-blue-600",
            "bg-blue-50",
            "text-blue-700",
            "shadow-glow-blue",
        ),
    };

    let conf_cls = match card.confidence {
        ConfidenceLevel::High => ("bg-slate-100 text-slate-800", "text-slate-700"),
        ConfidenceLevel::Medium => ("bg-amber-50 text-amber-900", "text-amber-700"),
        ConfidenceLevel::InsufficientData => ("bg-red-50 text-red-800", "text-red-700"),
    };

    let first_evidence = card.field_evidence.first().cloned();
    let card_evidence = card.field_evidence.clone();
    let metrics_for_drawer = metrics.clone();

    view! {
        <article class=format!("relative overflow-hidden rounded-2xl border bg-white p-6 shadow-3d card-3d fade-in {border_cls} {tone_shadow}")>
            {/* Decorative top-right accent */}
            <div class=format!("absolute top-0 right-0 w-12 h-12 {tone_bg} rounded-full blur-2xl -translate-y-2 opacity-40") aria-hidden="true"></div>

            <div class="relative z-10 flex flex-wrap items-start justify-between gap-3 mb-1">
                <div class="flex flex-wrap items-center gap-2">
                    <span class=format!("inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs font-bold ring-1 {badge_cls}")>
                        <CategoryIcon category=card.category class=icon_cls />
                        <span>{card.category.label()}</span>
                    </span>
                    <h4 class="text-lg font-bold text-slate-900 tracking-tight">{card.center_name.clone()}</h4>
                </div>
                <span class=format!("rounded-xl px-3 py-1 text-xs font-semibold {0} {1}", conf_cls.0, conf_cls.1)>
                    {card.confidence.label()}
                </span>
            </div>

            <p class="mt-3 text-base font-semibold leading-snug text-slate-900">
                {card.headline}
            </p>

            {/* Verified Deterministic Metric Chips */}
            <div class="mt-5 flex flex-wrap gap-2">
                {card.verified_metrics.into_iter().map(|metric| {
                    view! {
                        <span class="tabular-nums rounded-lg border border-slate-200 bg-slate-50/80 backdrop-blur-sm px-3 py-1.5 text-xs font-semibold text-slate-800 shadow-sm">
                            {metric}
                        </span>
                    }
                }).collect_view()}
            </div>

            {/* Main row: Sparkline + Field Note + Metric Donut */}
            <div class="mt-6 grid gap-5 md:grid-cols-12">
                {/* Attendance sparkline + reading comparison */}
                {metrics.as_ref().map(|m| {
                    let base_w = (m.baseline_reading_avg / 75.0 * 100.0).clamp(8.0, 100.0);
                    let end_val = m.endline_reading_latest.unwrap_or(0.0);
                    let end_w = (end_val / 75.0 * 100.0).clamp(8.0, 100.0);
                    let end_bar_cls = if m.outcome_delta_pct.unwrap_or(0.0) < 0.0 {
                        "bg-red-500"
                    } else {
                        "bg-emerald-600"
                    };
                    view! {
                        <div class="md:col-span-5 space-y-3 rounded-xl border border-slate-100/80 bg-gradient-to-br from-slate-50 to-white p-4 shadow-sm">
                            <div class="flex items-center justify-between">
                                <span class="text-[10px] font-bold uppercase tracking-wider text-slate-500">"Weekly Attendance"</span>
                                <span class="tabular-nums text-xs font-bold text-slate-700">{format!("Avg {:.1}%", m.attendance_rate_pct)}</span>
                            </div>
                            <WeeklyAttendanceSparkline metrics=m.clone() />
                            <div class="border-t border-slate-100 pt-2.5 space-y-1.5">
                                <div class="flex items-center justify-between text-[10px] font-semibold text-slate-500">
                                    <span>"Baseline vs Endline Score"</span>
                                    <span class="tabular-nums text-slate-800">{format!("{:.1} → {:.1}", m.baseline_reading_avg, end_val)}</span>
                                </div>
                                <div class="space-y-1">
                                    <div class="h-1.5 w-full overflow-hidden rounded-full bg-slate-200/70">
                                        <div class="h-full rounded-full bg-slate-500" style=format!("width: {base_w:.1}%")></div>
                                    </div>
                                    <div class="h-1.5 w-full overflow-hidden rounded-full bg-slate-200/70">
                                        <div class=format!("h-full rounded-full {end_bar_cls}") style=format!("width: {end_w:.1}%")></div>
                                    </div>
                                </div>
                            </div>
                        </div>
                    }
                })}

                {/* Field note highlight */}
                <div class="md:col-span-4 flex flex-col justify-between rounded-xl border border-slate-100/80 bg-gradient-to-br from-slate-50 to-white p-4 shadow-sm">
                    <div>
                        <p class="text-[10px] font-bold uppercase tracking-wider text-slate-500 mb-2">"Root Cause from Field Notes"</p>
                        {match first_evidence {
                            Some(ev) => view! {
                                <blockquote class="relative pl-4 border-l-3 border-l-blue-600 bg-slate-50/50 p-3.5 rounded-r-xl">
                                    <span class="italic text-sm text-slate-700">{format!("\"{}\"", ev.quote)}</span>
                                    <footer class="mt-2 flex items-center gap-2 text-[10px] font-medium text-slate-500">
                                        <span class="tabular-nums">{ev.date}</span>
                                        <span>"·"</span>
                                        <span>{ev.sender}</span>
                                    </footer>
                                </blockquote>
                            }.into_any(),
                            None => view! {
                                <p class="text-xs text-slate-500 italic">"No matching WhatsApp field note cited for this period."</p>
                            }.into_any(),
                        }}
                    </div>
                    {metrics.as_ref().map(|m| {
                        let total_wks = m.weekly_series.len().max(8) as u32;
                        view! {
                            <div class="mt-3 border-t border-slate-100 pt-2">
                                <span class="block text-[9px] font-bold uppercase tracking-wider text-slate-400 mb-1">"WhatsApp Check-In Coverage"</span>
                                <div class="flex flex-wrap gap-1">
                                    {(1..=total_wks).map(|w| {
                                        let missing = m.missing_whatsapp_weeks.contains(&w);
                                        let cls = if missing {
                                            "bg-amber-50 text-amber-800 border-amber-200"
                                        } else {
                                            "bg-emerald-50 text-emerald-800 border-emerald-200"
                                        };
                                        view! {
                                            <span class=format!("tabular-nums rounded border px-1.5 py-0.5 text-[9px] font-bold {cls}")>
                                                {format!("W{w}")}
                                            </span>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        }
                    })}
                </div>

                {/* Metric donut for data completeness */}
                {metrics.as_ref().map(|m| view! {
                    <div class="md:col-span-3 flex flex-col items-center justify-center rounded-xl border border-slate-100/80 bg-gradient-to-br from-slate-50 to-white p-4 shadow-sm">
                        <span class="text-[10px] font-bold uppercase tracking-wider text-slate-500 mb-2">"Data Completeness"</span>
                        <DonutChart value=m.data_completeness_pct threshold=75.0 />
                        <p class="tabular-nums mt-2 text-sm font-bold text-slate-900">
                            {format!("{:.1}%", m.data_completeness_pct)}
                        </p>
                    </div>
                })}
            </div>

            {/* Suggested Next Step */}
            <div class="mt-6 rounded-xl border border-blue-200/60 bg-gradient-to-br from-blue-50/60 to-white p-4 shadow-sm">
                <div class="flex items-center gap-2 mb-2">
                    <svg class="h-4 w-4 text-blue-600" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M13 2L3 14h9l-1 8 10-12h-9l1-8z" />
                    </svg>
                    <p class="text-xs font-bold uppercase tracking-wider text-blue-900">"Suggested Next Step"</p>
                </div>
                <p class="text-sm leading-relaxed text-slate-800">{card.recommended_action}</p>
            </div>

            {/* Collapsible Raw Evidence Drawer */}
            <div class="mt-6 border-t border-slate-100 pt-4">
                <button
                    type="button"
                    aria-expanded=move || show_raw.get()
                    on:click=move |_| show_raw.update(|v| *v = !*v)
                    class="w-full inline-flex cursor-pointer items-center justify-between gap-2 text-xs font-semibold text-blue-800 hover:text-blue-950 focus:outline-none focus:underline transition-colors"
                >
                    <span>
                        {move || if show_raw.get() {
                            "Hide Raw Evidence (CSV + WhatsApp)"
                        } else {
                            "View Raw Evidence (CSV + WhatsApp)"
                        }}
                    </span>
                    <svg
                        class=move || {
                            if show_raw.get() {
                                "h-4 w-4 rotate-90 transition-transform"
                            } else {
                                "h-4 w-4 transition-transform"
                            }
                        }
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="2"
                        aria-hidden="true"
                    >
                        <polyline points="9 18 15 12 9 6" />
                    </svg>
                </button>

                <Show when=move || show_raw.get()>
                    <div class="mt-4 space-y-4 rounded-xl border border-slate-200 bg-slate-50 p-4 shadow-sm">
                        {metrics_for_drawer.clone().map(|m| view! {
                            <div class="space-y-3">
                                <p class="font-bold uppercase tracking-wider text-slate-600 text-xs">"Deterministic CSV Breakdown"</p>
                                <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
                                    <StatChip label="Enrollment W1→4" value=format!("{:.1}", m.enrolled_students_early_avg) />
                                    <StatChip label="Enrollment W5→8" value=format!("{:.1}", m.enrolled_students_late_avg) />
                                    <StatChip label="Enrollment Δ" value=format!("{:+.1}%", m.enrollment_delta_pct) />
                                    <StatChip label="Sessions" value=format!("{}/{}", m.sessions_held_total, m.sessions_expected_total) />
                                    <StatChip label="Baseline→Endline" value=match (m.endline_reading_latest, m.outcome_delta_pct) {
                                        (Some(end), Some(delta)) => format!("{:.1} → {:.1} ({:+.1}%)", m.baseline_reading_avg, end, delta),
                                        _ => format!("{:.1} → Incomplete", m.baseline_reading_avg),
                                    } />
                                    <StatChip label="Completeness" value=format!("{:.1}%", m.data_completeness_pct) />
                                </div>
                            </div>
                        })}

                        <div class="pt-4 border-t border-slate-200">
                            <p class="font-bold uppercase tracking-wider text-slate-600 text-xs mb-3">"Verbatim WhatsApp Log"</p>
                            <div class="space-y-2">
                                {if !card_evidence.is_empty() {
                                    card_evidence.iter().map(|ev| view! {
                                        <EvidenceQuote date=ev.date.clone() sender=ev.sender.clone() quote=ev.quote.clone() />
                                    }).collect_view().into_any()
                                } else {
                                    view! { <div></div> }.into_any()
                                }}

                                {center_messages.iter().map(|msg| view! {
                                    <EvidenceQuote date=format!("{} {}", msg.date, msg.time) sender=msg.sender.clone() quote=msg.message.clone() />
                                }).collect_view()}
                            </div>
                        </div>
                    </div>
                </Show>
            </div>
        </article>
    }
}

#[component]
fn EvidenceQuote(date: String, sender: String, quote: String) -> impl IntoView {
    view! {
        <div class="rounded-lg border border-blue-100 bg-white/60 backdrop-blur-sm p-3 ring-1 ring-blue-100/50 shadow-sm">
            <div class="flex flex-wrap items-center gap-2 text-[10px] font-semibold text-blue-700 mb-1">
                <span class="tabular-nums">{date}</span>
                <span class="text-slate-400">"·"</span>
                <span>{sender}</span>
                <span class="rounded bg-blue-50 px-1.5 py-0.5 text-[9px]">"Cited"</span>
            </div>
            <p class="text-sm text-slate-800">{quote}</p>
        </div>
    }
}

#[component]
fn StatChip(label: &'static str, value: String) -> impl IntoView {
    view! {
        <div class="rounded bg-white p-2 ring-1 ring-slate-200/60 shadow-sm">
            <span class="block text-[10px] text-slate-400 uppercase tracking-wider">{label}</span>
            <span class="tabular-nums text-sm font-bold text-slate-900">{value}</span>
        </div>
    }
}

#[component]
fn DonutChart(value: f64, threshold: f64) -> impl IntoView {
    let clamped = value.clamp(0.0, 100.0);
    let stroke = if clamped >= threshold {
        "#15803D"
    } else if clamped >= 60.0 {
        "#D97706"
    } else {
        "#DC2626"
    };
    let dasharray = 283.0; // circumference of r=45 circle
    let dashoffset = dasharray * (1.0 - clamped / 100.0);

    view! {
        <svg viewBox="0 0 100 100" class="h-16 w-16" role="img" aria-label="Data completeness donut">
            <circle
                cx="50"
                cy="50"
                r="45"
                stroke="#E2E8F0"
                stroke-width="8"
                fill="none"
                stroke-linecap="round"
            />
            <circle
                cx="50"
                cy="50"
                r="45"
                stroke=stroke
                stroke-width="8"
                fill="none"
                stroke-linecap="round"
                stroke-dasharray=dasharray
                stroke-dashoffset=dashoffset
                class="transition-all duration-1000 ease-out"
            />
            <text
                x="50"
                y="54"
                text-anchor="middle"
                fill="#0F172A"
                font-size="11"
                font-weight="700"
                font-family="var(--font-mono)"
            >
                {format!("{:.0}", clamped)}
            </text>
        </svg>
    }
}

#[component]
fn WeeklyAttendanceSparkline(metrics: CenterMetrics) -> impl IntoView {
    let series = metrics.weekly_series;
    let count = series.len().max(1);
    let points: String = series
        .iter()
        .enumerate()
        .map(|(i, pt)| {
            let x = if count == 1 { 50.0 } else { 8.0 + (i as f64 / (count - 1) as f64) * 84.0 };
            let clamped = pt.attendance_rate_pct.clamp(0.0, 100.0);
            let y = 24.0 - (clamped / 100.0) * 18.0;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");

    let stroke = if metrics.attendance_dropoff_pct <= -20.0 {
        "#D97706"
    } else if metrics.outcome_delta_pct.unwrap_or(0.0) < 0.0 {
        "#DC2626"
    } else {
        "#1E40AF"
    };

    view! {
        <svg viewBox="0 0 100 28" class="h-8 w-full" role="img" aria-label="8-week attendance sparkline">
            <line x1="8" y1="24" x2="92" y2="24" stroke="#CBD5E1" stroke-width="1" />
            <polyline fill="none" stroke=stroke stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" points=points />
            {series.iter().enumerate().map(|(i, pt)| {
                let x = if count == 1 { 50.0 } else { 8.0 + (i as f64 / (count - 1) as f64) * 84.0 };
                let y = 24.0 - (pt.attendance_rate_pct.clamp(0.0, 100.0) / 100.0) * 18.0;
                view! {
                    <circle cx=format!("{x:.1}") cy=format!("{y:.1}") r="2.5" fill=stroke />
                }
            }).collect_view()}
        </svg>
    }
}

#[component]
fn CategoryIcon(category: DecisionCategory, class: &'static str) -> impl IntoView {
    match category {
        DecisionCategory::CriticalDivergence => view! {
            <svg class=format!("h-3.5 w-3.5 {class}") viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                <circle cx="12" cy="12" r="10" />
                <line x1="12" y1="8" x2="12" y2="12" />
                <line x1="12" y1="16" x2="12.01" y2="16" />
            </svg>
        }.into_any(),
        DecisionCategory::WatchDropoff => view! {
            <svg class=format!("h-3.5 w-3.5 {class}") viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                <polyline points="23 18 13.5 8.5 8.5 13.5 1 6" />
                <polyline points="17 18 23 18 23 12" />
            </svg>
        }.into_any(),
        DecisionCategory::BrightSpot => view! {
            <svg class=format!("h-3.5 w-3.5 {class}") viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                <polyline points="23 6 13.5 15.5 8.5 10.5 1 18" />
                <polyline points="17 6 23 6 23 12" />
            </svg>
        }.into_any(),
        DecisionCategory::OnTrack => view! {
            <svg class=format!("h-3.5 w-3.5 {class}") viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                <path d="M22 11.08V12a10 10 0 1 1-5.93-9.14" />
                <polyline points="22 4 12 14.01 9 11.01" />
            </svg>
        }.into_any(),
    }
}

fn filter_center_messages(messages: &[WhatsAppMessage], center_name: &str) -> Vec<WhatsAppMessage> {
    let target = center_name.to_lowercase();
    messages
        .iter()
        .filter(|m| {
            m.center_mentioned
                .as_ref()
                .map(|c| c.eq_ignore_ascii_case(center_name))
                .unwrap_or(false)
                || m.message.to_lowercase().contains(&target)
        })
        .cloned()
        .collect()
}

fn tab_class(active: bool) -> &'static str {
    if active {
        "cursor-pointer rounded-lg bg-blue-800 px-3 py-1.5 text-xs font-semibold text-white shadow-2xs transition"
    } else {
        "cursor-pointer rounded-lg px-3 py-1.5 text-xs font-semibold text-slate-600 transition hover:bg-slate-100 hover:text-slate-900"
    }
}