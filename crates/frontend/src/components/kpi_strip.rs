use leptos::prelude::*;
use shared::{AnalysisRun, RuleFlag};

#[component]
pub fn KpiStrip(run: ReadSignal<Option<AnalysisRun>>) -> impl IntoView {
    view! {
        {move || run.get().map(|data| {
            let summary = data.summary.clone();
            let metrics = data.deterministic_metrics.clone();

            let attention_count = metrics
                .iter()
                .filter(|m| m.has_flag(RuleFlag::DivergenceRisk) || m.has_flag(RuleFlag::DropoffRisk))
                .count() as u32;
            let gap_count = summary.flagged_gap_centers;
            let healthy_count = summary.active_centers.saturating_sub(attention_count as usize + gap_count);

            let outcome_text = match summary.verified_outcome_trend_pct {
                Some(val) => format!("{:+.1}%", val),
                None => "Insufficient Data".to_string(),
            };
            let outcome_badge_color = match summary.verified_outcome_trend_pct {
                Some(val) if val >= 0.0 => "emerald",
                Some(_) => "red",
                None => "amber",
            };

            let health_pct = summary.data_health_score_pct.clamp(0.0, 100.0);
            let health_bar_cls = if gap_count > 0 || health_pct < 85.0 {
                "bg-gradient-to-r from-amber-400 to-amber-600"
            } else {
                "bg-gradient-to-r from-emerald-400 to-emerald-600"
            };
            let health_subtitle = if gap_count == 1 {
                "1 Centre Flagged (DATA_GAP)".to_string()
            } else if gap_count > 1 {
                format!("{gap_count} Centres Flagged (DATA_GAP)")
            } else {
                "All Centres Verified (>=75%)".to_string()
            };

            // Aggregate weekly total enrollment across centers for Total Reach sparkline
            let max_weeks = metrics.iter().map(|m| m.weekly_series.len()).max().unwrap_or(0);
            let mut weekly_reach = vec![0u32; max_weeks];
            let mut weekly_att_avg = vec![0u32; max_weeks];
            let mut weekly_att_cnt = vec![0u32; max_weeks];
            for center in &metrics {
                for (idx, pt) in center.weekly_series.iter().enumerate() {
                    if idx < max_weeks {
                        weekly_reach[idx] += pt.enrolled_students;
                        weekly_att_avg[idx] += pt.attendance_rate_pct.round() as u32;
                        weekly_att_cnt[idx] += 1;
                    }
                }
            }
            let att_points: Vec<u32> = weekly_att_avg
                .into_iter()
                .zip(weekly_att_cnt)
                .map(|(s, c)| s.checked_div(c).unwrap_or(0))
                .collect();

            let max_reach = weekly_reach.iter().copied().max().unwrap_or(1).max(1) as f64;
            let verified_centers = summary.active_centers.saturating_sub(gap_count) as u32;

            // Outcome deltas per verified center for mini diverging bars
            let verified_outcomes: Vec<(String, f64)> = metrics
                .iter()
                .filter(|m| !m.has_flag(RuleFlag::DataGap))
                .filter_map(|m| m.outcome_delta_pct.map(|d| (m.center_name.clone(), d)))
                .collect();

            // Missing WhatsApp updates per center for mini bars
            let missing_per_center: Vec<(String, u32)> = metrics
                .iter()
                .map(|m| {
                    let short = m.center_name.chars().take(3).collect::<String>();
                    (short, m.missing_whatsapp_weeks.len() as u32)
                })
                .collect();
            let max_missing = missing_per_center
                .iter()
                .map(|(_, c)| *c)
                .max()
                .unwrap_or(1)
                .max(1) as f64;

            view! {
                <section aria-label="Programme KPI Summary" class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-5">
                    // KPI 1: Active Centres + Portfolio Status
                    <KpiCard
                        title="Active Centres"
                        value=summary.active_centers.to_string()
                        subtitle=format!("{attention_count} Alert · {gap_count} Gap · {healthy_count} Healthy")
                        badge_count=attention_count
                        badge_label="Needs Attention"
                        badge_color="red"
                        icon=view! {
                            <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M12 2L2 7l10 5 10-5-10-5z" />
                                <path d="M2 17l10 5 10-5" />
                                <path d="M2 12l10 5 10-5" />
                            </svg>
                        }
                        footer=view! {
                            <div class="space-y-1.5">
                                <p class="text-[10px] font-bold uppercase tracking-wider text-slate-400">"Avg Weekly Attendance %"</p>
                                <MiniBarRow values=att_points max_val=100.0 color="#2563EB" suffix="%" />
                            </div>
                        }.into_any()
                    />

                    // KPI 2: Total Reach + 8-Week Student Bars
                    <KpiCard
                        title="Total Reach"
                        value=summary.total_reach.to_string()
                        subtitle="Enrolled students (Latest week)".to_string()
                        badge_count=summary.total_reach
                        badge_label="Learners"
                        badge_color="blue"
                        icon=view! {
                            <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2" />
                                <circle cx="9" cy="7" r="4" />
                                <path d="M23 21v-2a4 4 0 0 0-3-3.87" />
                                <path d="M16 3.13a4 4 0 0 1 0 7.75" />
                            </svg>
                        }
                        footer=view! {
                            <div class="space-y-1.5">
                                <p class="text-[10px] font-bold uppercase tracking-wider text-slate-400">"8-Week Cohort Growth"</p>
                                <MiniBarRow values=weekly_reach max_val=max_reach color="#1E40AF" suffix="" />
                            </div>
                        }.into_any()
                    />

                    // KPI 3: Verified Outcome Trend + Center Delta Bars
                    <KpiCard
                        title="Verified Outcome"
                        value=outcome_text
                        subtitle="Excludes DATA_GAP centres".to_string()
                        badge_count=verified_centers
                        badge_label="Verified Centres"
                        badge_color=outcome_badge_color
                        icon=view! {
                            <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <polyline points="23 6 13.5 15.5 8.5 10.5 1 18" />
                                <polyline points="17 6 23 6 23 12" />
                            </svg>
                        }
                        footer=view! {
                            <div class="space-y-1.5">
                                <p class="text-[10px] font-bold uppercase tracking-wider text-slate-400">"Centre Reading Δ%"</p>
                                <div class="space-y-1">
                                    {verified_outcomes.into_iter().map(|(name, delta)| {
                                        let short = name.chars().take(3).collect::<String>();
                                        let w = (delta.abs() / 50.0 * 100.0).clamp(10.0, 100.0);
                                        let bar_cls = if delta < 0.0 { "bg-red-500" } else { "bg-emerald-600" };
                                        let txt_cls = if delta < 0.0 { "text-red-700" } else { "text-emerald-700" };
                                        view! {
                                            <div class="flex items-center gap-1.5 text-[10px]">
                                                <span class="w-6 font-semibold text-slate-500">{short}</span>
                                                <div class="h-1.5 flex-1 overflow-hidden rounded-full bg-slate-100">
                                                    <div class=format!("h-full rounded-full {bar_cls}") style=format!("width: {w:.0}%")></div>
                                                </div>
                                                <span class=format!("tabular-nums w-10 text-right font-bold {txt_cls}")>{format!("{:+.0}%", delta)}</span>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        }.into_any()
                    />

                    // KPI 4: Data Health Score with Circular Ring Gauge
                    <DataHealthCard
                        health_pct=health_pct
                        subtitle=health_subtitle
                        bar_cls=health_bar_cls
                    />

                    // KPI 5: Missing WhatsApp Updates + Per-Center Micro Bars
                    <KpiCard
                        title="Missing Notes"
                        value=summary.missing_whatsapp_updates_count.to_string()
                        subtitle="Silent facilitator weeks".to_string()
                        badge_count=summary.missing_whatsapp_updates_count as u32
                        badge_label="Week-logs"
                        badge_color="amber"
                        icon=view! {
                            <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" />
                                <line x1="12" y1="8" x2="12" y2="12" />
                                <line x1="12" y1="15" x2="12.01" y2="15" />
                            </svg>
                        }
                        footer=view! {
                            <div class="space-y-1.5">
                                <p class="text-[10px] font-bold uppercase tracking-wider text-slate-400">"Missing Weeks by Centre"</p>
                                <div class="flex items-end justify-between gap-1 pt-0.5">
                                    {missing_per_center.into_iter().map(|(short, cnt)| {
                                        let h = ((cnt as f64 / max_missing) * 20.0).max(4.0);
                                        let cls = if cnt >= 3 { "bg-amber-500" } else { "bg-blue-400" };
                                        view! {
                                            <div class="flex flex-1 flex-col items-center gap-0.5">
                                                <span class="tabular-nums text-[9px] font-bold text-slate-600">{cnt}</span>
                                                <div class=format!("w-full rounded-t {cls}") style=format!("height: {h:.0}px")></div>
                                                <span class="text-[9px] font-semibold text-slate-400">{short}</span>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        }.into_any()
                    />
                </section>
            }
        })}
    }
}

#[component]
fn KpiCard(
    title: &'static str,
    value: String,
    #[prop(into)] subtitle: String,
    badge_count: u32,
    badge_label: &'static str,
    badge_color: &'static str,
    icon: impl IntoView,
    footer: AnyView,
) -> impl IntoView {
    let (text_cls, bg_cls, accent_via) = match badge_color {
        "red" => ("text-red-700", "bg-red-50", "via-red-500"),
        "blue" => ("text-blue-700", "bg-blue-50", "via-blue-500"),
        "emerald" => ("text-emerald-700", "bg-emerald-50", "via-emerald-500"),
        "amber" => ("text-amber-700", "bg-amber-50", "via-amber-500"),
        _ => ("text-slate-700", "bg-slate-50", "via-slate-400"),
    };

    view! {
        <article class="relative flex flex-col justify-between overflow-hidden rounded-2xl p-5 glass-panel card-3d border border-slate-200/60 bg-gradient-to-br from-white to-slate-50/40 shadow-3d fade-in stagger-1">
            <div
                class=format!("absolute top-0 left-0 w-full h-1 bg-gradient-to-r from-transparent {accent_via} to-transparent opacity-60")
                aria-hidden="true"
            ></div>

            <div>
                <div class="flex items-start justify-between gap-2">
                    <div>
                        <p class="text-[11px] font-bold uppercase tracking-wider text-slate-500">{title}</p>
                        <p class="tabular-nums mt-1.5 text-2xl font-bold text-slate-900 sm:text-3xl">{value}</p>
                        <p class="text-[11px] font-medium text-slate-500 mt-1">{subtitle}</p>
                    </div>
                    <div class=format!("flex h-9 w-9 shrink-0 items-center justify-center rounded-xl {bg_cls} {text_cls} shadow-xs")>
                        {icon}
                    </div>
                </div>

                <div class="mt-3">
                    <span class=format!("badge-3d {bg_cls} {text_cls}")>
                        {format!("{badge_count} {badge_label}")}
                    </span>
                </div>
            </div>

            <div class="mt-4 border-t border-slate-100/80 pt-3">
                {footer}
            </div>
        </article>
    }
}

#[component]
fn MiniBarRow(values: Vec<u32>, max_val: f64, color: &'static str, suffix: &'static str) -> impl IntoView {
    let denom = if max_val <= 0.0 { 1.0 } else { max_val };
    let count = values.len().max(1);
    let step = 100.0 / count as f64;
    let bar_w = (step * 0.65).clamp(4.0, 10.0);

    view! {
        <svg viewBox="0 0 100 28" class="h-7 w-full" role="img" aria-label="Weekly trend bars">
            {values.into_iter().enumerate().map(|(i, val)| {
                let h = ((val as f64 / denom) * 22.0).max(3.0);
                let x = (i as f64) * step + 1.0;
                let y = 26.0 - h;
                let title_txt = format!("W{}: {}{}", i + 1, val, suffix);
                view! {
                    <rect
                        x=format!("{x:.1}")
                        y=format!("{y:.1}")
                        width=format!("{bar_w:.1}")
                        height=format!("{h:.1}")
                        rx="1.5"
                        fill=color
                        fill-opacity="0.82"
                    >
                        <title>{title_txt}</title>
                    </rect>
                }
            }).collect_view()}
        </svg>
    }
}

#[component]
fn DataHealthCard(
    health_pct: f64,
    subtitle: String,
    bar_cls: &'static str,
) -> impl IntoView {
    let (stroke_hex, text_cls, bg_cls) = if health_pct >= 85.0 {
        ("#15803D", "text-emerald-700", "bg-emerald-50")
    } else {
        ("#D97706", "text-amber-700", "bg-amber-50")
    };
    let circ = 138.2; // 2 * pi * 22
    let offset = circ * (1.0 - (health_pct / 100.0));

    view! {
        <article class="relative flex flex-col justify-between overflow-hidden rounded-2xl p-5 glass-panel card-3d border border-slate-200/60 bg-gradient-to-br from-white to-slate-50/40 shadow-3d fade-in stagger-1">
            <div class="absolute top-0 left-0 w-full h-1 bg-gradient-to-r from-transparent via-amber-500 to-transparent opacity-60" aria-hidden="true"></div>

            <div class="flex items-start justify-between gap-2">
                <div>
                    <p class="text-[11px] font-bold uppercase tracking-wider text-slate-500">"Data Health"</p>
                    <p class="tabular-nums mt-1.5 text-2xl font-bold text-slate-900 sm:text-3xl">
                        {format!("{:.1}%", health_pct)}
                    </p>
                    <p class="text-[11px] font-medium text-slate-600 mt-1">{subtitle}</p>
                </div>
                <div class=format!("flex h-12 w-12 shrink-0 items-center justify-center rounded-xl {bg_cls} {text_cls}")>
                    <svg viewBox="0 0 56 56" class="h-11 w-11" role="img" aria-label="Data health ring">
                        <circle cx="28" cy="28" r="22" stroke="#E2E8F0" stroke-width="5" fill="none" />
                        <circle
                            cx="28"
                            cy="28"
                            r="22"
                            stroke=stroke_hex
                            stroke-width="5"
                            fill="none"
                            stroke-linecap="round"
                            stroke-dasharray=circ
                            stroke-dashoffset=offset
                            transform="rotate(-90 28 28)"
                        />
                    </svg>
                </div>
            </div>

            <div class="mt-4 border-t border-slate-100/80 pt-3">
                <div class="flex justify-between text-[10px] font-bold text-slate-500 mb-1">
                    <span>"Threshold: 75%"</span>
                    <span class="tabular-nums">{format!("{:.0}%", health_pct)}</span>
                </div>
                <div class="relative h-2 w-full overflow-hidden rounded-full bg-slate-100 border border-slate-200/50">
                    <div class="pointer-events-none absolute top-0 bottom-0 left-[75%] z-10 border-l border-slate-600/70"></div>
                    <div
                        class=format!("h-full rounded-full transition-all duration-1000 ease-out {bar_cls}")
                        style=format!("width: {health_pct:.1}%")
                    ></div>
                </div>
                <p class="mt-1.5 text-[10px] text-slate-500">
                    "Weighted assessment completeness"
                </p>
            </div>
        </article>
    }
}
