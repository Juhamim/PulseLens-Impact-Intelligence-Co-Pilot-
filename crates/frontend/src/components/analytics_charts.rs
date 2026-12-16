use std::collections::HashSet;

use leptos::prelude::*;
use shared::{AnalysisRun, CenterMetrics, RuleFlag, WhatsAppMessage};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HubTab {
    Visuals,
    TelemetryTable,
    FieldStream,
}

#[component]
pub fn AnalyticsCharts(run: ReadSignal<Option<AnalysisRun>>) -> impl IntoView {
    let active_tab = RwSignal::new(HubTab::Visuals);
    let selected_center = RwSignal::new(Option::<String>::None);
    let notes_filter_center = RwSignal::new(String::from("ALL"));
    let notes_search = RwSignal::new(String::new());

    view! {
        {move || run.get().map(|data| {
            let metrics = data.deterministic_metrics.clone();
            let messages = data.whatsapp_messages.clone();

            // Resolve active selected center (default to first flagged center, or first center)
            let default_center_name = metrics
                .iter()
                .find(|m| !m.flags.is_empty())
                .or_else(|| metrics.first())
                .map(|m| m.center_name.clone())
                .unwrap_or_default();

            let active_center_name = selected_center
                .get()
                .filter(|name| metrics.iter().any(|m| m.center_name == *name))
                .unwrap_or(default_center_name);

            let active_center_metrics = metrics
                .iter()
                .find(|m| m.center_name == active_center_name)
                .cloned();

            let current_tab = active_tab.get();
            let msg_count = messages.len();
            let center_count = metrics.len();

            view! {
                <section aria-label="Interactive Programme Analytics" class="rounded-2xl glass-panel border border-slate-200/70 p-5 sm:p-6 shadow-3d fade-in stagger-2">
                    // Hub Header + Mode Switcher
                    <div class="flex flex-wrap items-center justify-between gap-4 border-b border-slate-200/70 pb-4">
                        <div>
                            <div class="flex items-center gap-2.5">
                                <span class="flex h-8 w-8 items-center justify-center rounded-xl bg-gradient-to-br from-blue-700 to-indigo-800 text-white shadow-sm">
                                    <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                                        <path d="M3 3v18h18" />
                                        <path d="M18 9l-5 5-4-4-3 3" />
                                    </svg>
                                </span>
                                <div>
                                    <h2 class="text-base font-bold text-slate-900 sm:text-lg">
                                        "Programme Visual Intelligence & Telemetry"
                                    </h2>
                                    <p class="text-xs text-slate-500">
                                        "Interactive SVG analytics computed from deterministic weekly CSV rows & field logs"
                                    </p>
                                </div>
                            </div>
                        </div>

                        <div class="inline-flex flex-wrap rounded-xl border border-slate-200 bg-slate-100/70 p-1" role="tablist" aria-label="Analytics view mode">
                            <button
                                type="button"
                                role="tab"
                                aria-selected=move || active_tab.get() == HubTab::Visuals
                                on:click=move |_| active_tab.set(HubTab::Visuals)
                                class=move || hub_tab_cls(active_tab.get() == HubTab::Visuals)
                            >
                                "Visual Analytics"
                            </button>
                            <button
                                type="button"
                                role="tab"
                                aria-selected=move || active_tab.get() == HubTab::TelemetryTable
                                on:click=move |_| active_tab.set(HubTab::TelemetryTable)
                                class=move || hub_tab_cls(active_tab.get() == HubTab::TelemetryTable)
                            >
                                {format!("Centre Matrix ({center_count})")}
                            </button>
                            <button
                                type="button"
                                role="tab"
                                aria-selected=move || active_tab.get() == HubTab::FieldStream
                                on:click=move |_| active_tab.set(HubTab::FieldStream)
                                class=move || hub_tab_cls(active_tab.get() == HubTab::FieldStream)
                            >
                                {format!("WhatsApp Stream ({msg_count})")}
                            </button>
                        </div>
                    </div>

                    // TAB 1: Visual Analytics
                    {(current_tab == HubTab::Visuals).then(|| {
                        let metrics_quadrant = metrics.clone();
                        let metrics_drilldown_pills = metrics.clone();
                        let metrics_bars = metrics.clone();
                        let metrics_heatmap = metrics.clone();
                        let msgs_heatmap = messages.clone();

                        view! {
                            <div class="mt-5 space-y-6">
                                // Row 1: Quadrant Scatter + 8-Week Center Drilldown
                                <div class="grid grid-cols-1 gap-6 xl:grid-cols-12">
                                    // Left: Divergence Quadrant Plot
                                    <div class="xl:col-span-5 rounded-xl border border-slate-200/80 bg-white/80 p-4 shadow-2xs">
                                        <div class="flex items-center justify-between gap-2 mb-2">
                                            <div>
                                                <h3 class="text-xs font-bold uppercase tracking-wider text-slate-700">
                                                    "Reach Growth vs. Reading Outcome"
                                                </h3>
                                                <p class="text-[11px] text-slate-500">
                                                    "Click a centre bubble to inspect its 8-week curve"
                                                </p>
                                            </div>
                                            <span class="rounded-md bg-red-50 px-2 py-0.5 text-[10px] font-bold text-red-700 ring-1 ring-red-200">
                                                "Quadrant Check"
                                            </span>
                                        </div>

                                        <DivergenceQuadrantSvg
                                            metrics=metrics_quadrant
                                            selected_name=active_center_name.clone()
                                            on_select=Callback::new(move |name: String| selected_center.set(Some(name)))
                                        />
                                    </div>

                                    // Right: 8-Week Center Drilldown Chart
                                    <div class="xl:col-span-7 rounded-xl border border-slate-200/80 bg-white/80 p-4 shadow-2xs">
                                        <div class="flex flex-wrap items-center justify-between gap-2 mb-3">
                                            <div>
                                                <h3 class="text-xs font-bold uppercase tracking-wider text-slate-700">
                                                    "8-Week Centre Trajectory Drill-Down"
                                                </h3>
                                                <p class="text-[11px] text-slate-500">
                                                    "Bars: Enrolled Students · Blue Line: Attendance % · Green/Red: Endline Score"
                                                </p>
                                            </div>
                                            <div class="flex flex-wrap gap-1.5">
                                                {metrics_drilldown_pills.into_iter().map(|m| {
                                                    let name = m.center_name.clone();
                                                    let name_click = name.clone();
                                                    let is_sel = name == active_center_name;
                                                    let dot_cls = center_dot_class(&m);
                                                    let btn_cls = if is_sel {
                                                        "inline-flex cursor-pointer items-center gap-1.5 rounded-lg bg-blue-800 px-2.5 py-1 text-xs font-semibold text-white shadow-xs"
                                                    } else {
                                                        "inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1 text-xs font-medium text-slate-700 hover:bg-slate-100"
                                                    };
                                                    view! {
                                                        <button
                                                            type="button"
                                                            on:click=move |_| selected_center.set(Some(name_click.clone()))
                                                            class=btn_cls
                                                        >
                                                            <span class=format!("h-2 w-2 rounded-full {dot_cls}") aria-hidden="true"></span>
                                                            <span>{name}</span>
                                                        </button>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </div>

                                        {active_center_metrics.clone().map(|m| view! {
                                            <CenterTrajectoryPanel metrics=m />
                                        })}
                                    </div>
                                </div>

                                // Row 2: Completeness vs Attendance Bars + 8-Week Reporting Heatmap
                                <div class="grid grid-cols-1 gap-6 xl:grid-cols-12">
                                    <div class="xl:col-span-6 rounded-xl border border-slate-200/80 bg-white/80 p-4 shadow-2xs">
                                        <div class="flex items-center justify-between gap-2 mb-3">
                                            <div>
                                                <h3 class="text-xs font-bold uppercase tracking-wider text-slate-700">
                                                    "Attendance vs. Assessment Completeness"
                                                </h3>
                                                <p class="text-[11px] text-slate-500">
                                                    "75% vertical dashed marker shows DATA_GAP guardrail threshold"
                                                </p>
                                            </div>
                                            <div class="flex items-center gap-3 text-[10px] font-semibold text-slate-600">
                                                <span class="inline-flex items-center gap-1">
                                                    <span class="h-2 w-2 rounded-xs bg-blue-600"></span>"Attendance"
                                                </span>
                                                <span class="inline-flex items-center gap-1">
                                                    <span class="h-2 w-2 rounded-xs bg-emerald-600"></span>"Completeness"
                                                </span>
                                            </div>
                                        </div>

                                        <CentreComparisonBars
                                            metrics=metrics_bars
                                            selected_name=active_center_name.clone()
                                            on_select=Callback::new(move |name: String| selected_center.set(Some(name)))
                                        />
                                    </div>

                                    <div class="xl:col-span-6 rounded-xl border border-slate-200/80 bg-white/80 p-4 shadow-2xs">
                                        <div class="flex flex-wrap items-center justify-between gap-2 mb-3">
                                            <div>
                                                <h3 class="text-xs font-bold uppercase tracking-wider text-slate-700">
                                                    "Weekly Field & Assessment Coverage Heatmap"
                                                </h3>
                                                <p class="text-[11px] text-slate-500">
                                                    "5 Centres × 8 Weeks: tracks missing endline scores & silent WhatsApp weeks"
                                                </p>
                                            </div>
                                        </div>

                                        <CoverageHeatmap
                                            metrics=metrics_heatmap
                                            messages=msgs_heatmap
                                            selected_name=active_center_name
                                            on_select=Callback::new(move |name: String| selected_center.set(Some(name)))
                                        />
                                    </div>
                                </div>
                            </div>
                        }
                    })}

                    // TAB 2: Full Centre Telemetry Table
                    {(current_tab == HubTab::TelemetryTable).then(|| {
                        let table_metrics = metrics.clone();
                        view! {
                            <div class="mt-5 overflow-x-auto rounded-xl border border-slate-200 bg-white">
                                <table class="min-w-full divide-y divide-slate-200 text-left text-xs">
                                    <thead class="bg-slate-50 text-[11px] font-bold uppercase tracking-wider text-slate-600">
                                        <tr>
                                            <th class="px-4 py-3">"Centre"</th>
                                            <th class="px-4 py-3">"Students"</th>
                                            <th class="px-4 py-3">"Reach Δ (W1–4→5–8)"</th>
                                            <th class="px-4 py-3">"Attendance"</th>
                                            <th class="px-4 py-3">"3-Wk Dropoff"</th>
                                            <th class="px-4 py-3">"Reading (Base→End)"</th>
                                            <th class="px-4 py-3">"Completeness"</th>
                                            <th class="px-4 py-3">"Missing WA"</th>
                                            <th class="px-4 py-3">"Deterministic Flags"</th>
                                        </tr>
                                    </thead>
                                    <tbody class="divide-y divide-slate-100 bg-white">
                                        {table_metrics.into_iter().map(|m| {
                                            let reach_cls = if m.enrollment_delta_pct >= 15.0 {
                                                "text-blue-800 font-bold"
                                            } else {
                                                "text-slate-700"
                                            };
                                            let drop_cls = if m.attendance_dropoff_pct <= -20.0 {
                                                "text-amber-800 font-bold"
                                            } else {
                                                "text-slate-600"
                                            };
                                            let comp_cls = if m.data_completeness_pct < 75.0 {
                                                "bg-amber-500"
                                            } else {
                                                "bg-emerald-600"
                                            };
                                            let missing_wa = if m.missing_whatsapp_weeks.is_empty() {
                                                "None".to_string()
                                            } else {
                                                m.missing_whatsapp_weeks
                                                    .iter()
                                                    .map(|w| format!("W{w}"))
                                                    .collect::<Vec<_>>()
                                                    .join(", ")
                                            };
                                            let name_btn = m.center_name.clone();

                                            view! {
                                                <tr class="hover:bg-blue-50/30 transition-colors">
                                                    <td class="px-4 py-3 font-bold text-slate-900">
                                                        <button
                                                            type="button"
                                                            on:click=move |_| {
                                                                selected_center.set(Some(name_btn.clone()));
                                                                active_tab.set(HubTab::Visuals);
                                                            }
                                                            class="cursor-pointer text-left hover:text-blue-800 hover:underline"
                                                        >
                                                            {m.center_name.clone()}
                                                        </button>
                                                        <span class="block text-[10px] font-normal text-slate-400 tabular-nums">{m.center_id.clone()}</span>
                                                    </td>
                                                    <td class="px-4 py-3 tabular-nums font-semibold text-slate-800">
                                                        {m.enrolled_students_latest}
                                                    </td>
                                                    <td class=format!("px-4 py-3 tabular-nums {reach_cls}")>
                                                        {format!("{:+.1}%", m.enrollment_delta_pct)}
                                                        <span class="block text-[10px] font-normal text-slate-400">
                                                            {format!("{:.1} → {:.1}", m.enrolled_students_early_avg, m.enrolled_students_late_avg)}
                                                        </span>
                                                    </td>
                                                    <td class="px-4 py-3 tabular-nums font-semibold text-slate-800">
                                                        {format!("{:.1}%", m.attendance_rate_pct)}
                                                    </td>
                                                    <td class=format!("px-4 py-3 tabular-nums {drop_cls}")>
                                                        {format!("{:+.1}%", m.attendance_dropoff_pct)}
                                                    </td>
                                                    <td class="px-4 py-3 tabular-nums">
                                                        {match (m.endline_reading_latest, m.outcome_delta_pct) {
                                                            (Some(end), Some(delta)) => {
                                                                let d_cls = if delta < 0.0 { "text-red-700 font-bold" } else { "text-emerald-700 font-bold" };
                                                                view! {
                                                                    <span class=d_cls>{format!("{:+.1}%", delta)}</span>
                                                                    <span class="block text-[10px] text-slate-500">{format!("{:.1} → {:.1}", m.baseline_reading_avg, end)}</span>
                                                                }.into_any()
                                                            }
                                                            _ => view! {
                                                                <span class="rounded bg-amber-100 px-1.5 py-0.5 text-[10px] font-bold text-amber-900">
                                                                    "Suppressed (DATA_GAP)"
                                                                </span>
                                                            }.into_any(),
                                                        }}
                                                    </td>
                                                    <td class="px-4 py-3">
                                                        <div class="flex items-center gap-2">
                                                            <div class="h-2 w-16 overflow-hidden rounded-full bg-slate-100">
                                                                <div class=format!("h-full rounded-full {comp_cls}") style=format!("width: {:.0}%", m.data_completeness_pct)></div>
                                                            </div>
                                                            <span class="tabular-nums font-semibold text-slate-800">{format!("{:.1}%", m.data_completeness_pct)}</span>
                                                        </div>
                                                    </td>
                                                    <td class="px-4 py-3 tabular-nums text-slate-600">{missing_wa}</td>
                                                    <td class="px-4 py-3">
                                                        <div class="flex flex-wrap gap-1">
                                                            {if m.flags.is_empty() {
                                                                view! {
                                                                    <span class="rounded-md bg-blue-50 px-2 py-0.5 text-[10px] font-bold text-blue-800 ring-1 ring-blue-200">
                                                                        "ON_TRACK"
                                                                    </span>
                                                                }.into_any()
                                                            } else {
                                                                m.flags.iter().map(|f| {
                                                                    let cls = match f {
                                                                        RuleFlag::DataGap => "bg-amber-100 text-amber-900 ring-amber-300",
                                                                        RuleFlag::DivergenceRisk => "bg-red-100 text-red-800 ring-red-300",
                                                                        RuleFlag::DropoffRisk => "bg-amber-50 text-amber-800 ring-amber-200",
                                                                        RuleFlag::PositiveOutlier => "bg-emerald-100 text-emerald-800 ring-emerald-300",
                                                                    };
                                                                    view! {
                                                                        <span class=format!("rounded-md px-2 py-0.5 text-[10px] font-bold ring-1 {cls}")>
                                                                            {f.as_str()}
                                                                        </span>
                                                                    }
                                                                }).collect_view().into_any()
                                                            }}
                                                        </div>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        }
                    })}

                    // TAB 3: Searchable WhatsApp Field Stream
                    {(current_tab == HubTab::FieldStream).then(|| {
                        let center_opts: Vec<String> = metrics.iter().map(|m| m.center_name.clone()).collect();
                        let selected_filter = notes_filter_center.get();
                        let query = notes_search.get().trim().to_ascii_lowercase();
                        let filtered: Vec<WhatsAppMessage> = messages
                            .iter()
                            .filter(|msg| {
                                let center_ok = selected_filter == "ALL"
                                    || msg
                                        .center_mentioned
                                        .as_ref()
                                        .map(|c| c.eq_ignore_ascii_case(&selected_filter))
                                        .unwrap_or(false);
                                let query_ok = query.is_empty()
                                    || msg.message.to_ascii_lowercase().contains(&query)
                                    || msg.sender.to_ascii_lowercase().contains(&query);
                                center_ok && query_ok
                            })
                            .cloned()
                            .collect();
                        let shown_count = filtered.len();

                        view! {
                            <div class="mt-5 space-y-4">
                                <div class="flex flex-wrap items-center justify-between gap-3">
                                    <div class="flex flex-wrap items-center gap-1.5">
                                        <button
                                            type="button"
                                            on:click=move |_| notes_filter_center.set("ALL".into())
                                            class=move || filter_pill_cls(notes_filter_center.get() == "ALL")
                                        >
                                            "All Centres"
                                        </button>
                                        {center_opts.into_iter().map(|name| {
                                            let n_click = name.clone();
                                            let n_chk = name.clone();
                                            view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| notes_filter_center.set(n_click.clone())
                                                    class=move || filter_pill_cls(notes_filter_center.get() == n_chk)
                                                >
                                                    {name}
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                    <div class="flex items-center gap-2">
                                        <input
                                            type="search"
                                            prop:value=move || notes_search.get()
                                            on:input=move |ev| notes_search.set(event_target_value(&ev))
                                            placeholder="Filter quotes or facilitator..."
                                            class="w-56 rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-xs text-slate-900 focus:border-blue-600 focus:outline-none"
                                        />
                                        <span class="tabular-nums text-xs font-semibold text-slate-500">
                                            {format!("{shown_count} notes")}
                                        </span>
                                    </div>
                                </div>

                                <div class="grid max-h-96 grid-cols-1 gap-3 overflow-y-auto pr-1 md:grid-cols-2">
                                    {filtered.into_iter().map(|msg| {
                                        let initial = msg.sender.chars().next().unwrap_or('F').to_uppercase().to_string();
                                        let center_badge = msg.center_mentioned.clone().unwrap_or_else(|| "Unattributed".to_string());
                                        let wk_label = msg.week_index.map(|w| format!("W{w}")).unwrap_or_else(|| "—".into());
                                        view! {
                                            <div class="rounded-xl border border-slate-200 bg-white p-3.5 shadow-2xs">
                                                <div class="flex items-center justify-between gap-2">
                                                    <div class="flex items-center gap-2">
                                                        <span class="flex h-7 w-7 items-center justify-center rounded-full bg-blue-100 text-xs font-bold text-blue-900">
                                                            {initial}
                                                        </span>
                                                        <div>
                                                            <p class="text-xs font-bold text-slate-900">{msg.sender}</p>
                                                            <p class="tabular-nums text-[10px] text-slate-500">{format!("{} · {}", msg.date, msg.time)}</p>
                                                        </div>
                                                    </div>
                                                    <div class="flex items-center gap-1.5">
                                                        <span class="rounded bg-slate-100 px-2 py-0.5 text-[10px] font-semibold text-slate-700">{center_badge}</span>
                                                        <span class="tabular-nums rounded bg-blue-50 px-1.5 py-0.5 text-[10px] font-bold text-blue-800">{wk_label}</span>
                                                    </div>
                                                </div>
                                                <p class="mt-2.5 text-xs leading-relaxed text-slate-700">{msg.message}</p>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        }
                    })}
                </section>
            }
        })}
    }
}

#[component]
fn DivergenceQuadrantSvg(
    metrics: Vec<CenterMetrics>,
    selected_name: String,
    on_select: Callback<String>,
) -> impl IntoView {
    // Plot coordinates: X = enrollment_delta_pct [-15, 50], Y = outcome_delta_pct [-25, 55]
    let x_min = -15.0_f64;
    let x_max = 50.0_f64;
    let y_min = -25.0_f64;
    let y_max = 55.0_f64;

    let map_x = |v: f64| -> f64 {
        let clamped = v.clamp(x_min, x_max);
        44.0 + ((clamped - x_min) / (x_max - x_min)) * 290.0
    };
    let map_y = |v: f64| -> f64 {
        let clamped = v.clamp(y_min, y_max);
        190.0 - ((clamped - y_min) / (y_max - y_min)) * 165.0
    };

    let zero_x = map_x(0.0);
    let zero_y = map_y(0.0);
    let div_x = map_x(15.0);
    let bright_y = map_y(30.0);

    let verified_centers: Vec<CenterMetrics> = metrics
        .iter()
        .filter(|m| !m.has_flag(RuleFlag::DataGap) && m.outcome_delta_pct.is_some())
        .cloned()
        .collect();
    let gap_centers: Vec<CenterMetrics> = metrics
        .iter()
        .filter(|m| m.has_flag(RuleFlag::DataGap))
        .cloned()
        .collect();

    view! {
        <div>
            <svg viewBox="0 0 360 220" class="w-full h-56" role="img" aria-label="Enrollment growth versus reading score quadrant plot">
                // Bright Spot zone (Outcome >= +30%)
                <rect
                    x="44"
                    y="25"
                    width="290"
                    height=format!("{:.1}", bright_y - 25.0)
                    fill="#DCFCE7"
                    fill-opacity="0.45"
                />
                <text x="50" y="38" fill="#166534" font-size="8.5" font-weight="700">
                    "BRIGHT SPOT ZONE (>= +30% SCORE)"
                </text>

                // Divergence Risk zone (Enrollment >= +15% and Outcome <= 0%)
                <rect
                    x=format!("{div_x:.1}")
                    y=format!("{zero_y:.1}")
                    width=format!("{:.1}", 334.0 - div_x)
                    height=format!("{:.1}", 190.0 - zero_y)
                    fill="#FEE2E2"
                    fill-opacity="0.55"
                />
                <text x=format!("{:.1}", div_x + 5.0) y="182" fill="#991B1B" font-size="8.5" font-weight="700">
                    "DIVERGENCE RISK"
                </text>

                // Grid & zero axes
                <rect x="44" y="25" width="290" height="165" fill="none" stroke="#CBD5E1" stroke-width="1" />
                <line x1=format!("{zero_x:.1}") y1="25" x2=format!("{zero_x:.1}") y2="190" stroke="#94A3B8" stroke-dasharray="3 3" stroke-width="1" />
                <line x1="44" y1=format!("{zero_y:.1}") x2="334" y2=format!("{zero_y:.1}") stroke="#94A3B8" stroke-dasharray="3 3" stroke-width="1" />

                // Axis labels
                <text x="189" y="210" text-anchor="middle" fill="#475569" font-size="9" font-weight="600">
                    "Enrollment Growth (W1–4 vs W5–8) %"
                </text>
                <text x="14" y="108" text-anchor="middle" transform="rotate(-90 14 108)" fill="#475569" font-size="9" font-weight="600">
                    "Reading Score Δ%"
                </text>
                <text x="38" y=format!("{:.1}", zero_y + 3.0) text-anchor="end" fill="#64748B" font-size="8">"0%"</text>
                <text x=format!("{zero_x:.1}") y="200" text-anchor="middle" fill="#64748B" font-size="8">"0%"</text>
                <text x="330" y="200" text-anchor="end" fill="#64748B" font-size="8">"+50%"</text>
                <text x="38" y="31" text-anchor="end" fill="#64748B" font-size="8">"+55%"</text>

                // Plot verified center bubbles
                {verified_centers.into_iter().map(|m| {
                    let cx = map_x(m.enrollment_delta_pct);
                    let out_pct = m.outcome_delta_pct.unwrap_or(0.0);
                    let cy = map_y(out_pct);
                    let r = (7.0 + (m.enrolled_students_latest as f64 / 7.0)).clamp(7.0, 15.0);
                    let fill = if m.has_flag(RuleFlag::DivergenceRisk) {
                        "#DC2626"
                    } else if m.has_flag(RuleFlag::DropoffRisk) {
                        "#D97706"
                    } else if m.has_flag(RuleFlag::PositiveOutlier) {
                        "#15803D"
                    } else {
                        "#1E40AF"
                    };
                    let is_sel = m.center_name == selected_name;
                    let ring_stroke = if is_sel { "#0F172A" } else { "#FFFFFF" };
                    let ring_width = if is_sel { "2.5" } else { "1.5" };
                    let name_click = m.center_name.clone();
                    let label_x = if cx > 250.0 { cx - r - 4.0 } else { cx + r + 4.0 };
                    let anchor = if cx > 250.0 { "end" } else { "start" };
                    let label_y = (cy + 3.0).clamp(36.0, 182.0);
                    let label_text = format!("{} ({:+.0}%, {:+.0}%)", m.center_name, m.enrollment_delta_pct, out_pct);

                    view! {
                        <g
                            class="cursor-pointer"
                            on:click=move |_| on_select.run(name_click.clone())
                        >
                            <circle
                                cx=format!("{cx:.1}")
                                cy=format!("{cy:.1}")
                                r=format!("{r:.1}")
                                fill=fill
                                fill-opacity="0.88"
                                stroke=ring_stroke
                                stroke-width=ring_width
                            />
                            <text
                                x=format!("{label_x:.1}")
                                y=format!("{label_y:.1}")
                                text-anchor=anchor
                                fill="#0F172A"
                                font-size="9"
                                font-weight="700"
                            >
                                {label_text}
                            </text>
                        </g>
                    }
                }).collect_view()}
            </svg>

            {(!gap_centers.is_empty()).then(|| view! {
                <div class="mt-2 flex flex-wrap items-center gap-2 rounded-lg border border-amber-200 bg-amber-50/70 px-3 py-2 text-[11px] text-amber-900">
                    <span class="font-bold">"Excluded from plot (DATA_GAP):"</span>
                    {gap_centers.into_iter().map(|g| {
                        let name_click = g.center_name.clone();
                        view! {
                            <button
                                type="button"
                                on:click=move |_| on_select.run(name_click.clone())
                                class="cursor-pointer rounded bg-white px-2 py-0.5 font-semibold text-amber-900 ring-1 ring-amber-300 hover:bg-amber-100"
                            >
                                {format!("{} ({:.1}% complete)", g.center_name, g.data_completeness_pct)}
                            </button>
                        }
                    }).collect_view()}
                </div>
            })}
        </div>
    }
}

#[component]
fn CenterTrajectoryPanel(metrics: CenterMetrics) -> impl IntoView {
    let series = metrics.weekly_series.clone();
    let n = series.len().max(1);
    let max_enrolled = series
        .iter()
        .map(|p| p.enrolled_students)
        .max()
        .unwrap_or(40)
        .max(10) as f64;

    let x_for = |idx: usize| -> f64 {
        if n == 1 {
            210.0
        } else {
            42.0 + (idx as f64 / (n - 1) as f64) * 336.0
        }
    };

    // Attendance polyline (0..100%) mapped onto Y [25..155]
    let att_points: String = series
        .iter()
        .enumerate()
        .map(|(i, pt)| {
            let x = x_for(i);
            let y = 155.0 - (pt.attendance_rate_pct.clamp(0.0, 100.0) / 100.0) * 125.0;
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");

    // Reading score trajectory (baseline & endline scaled 30..70)
    let min_score = 30.0_f64;
    let max_score = 70.0_f64;
    let score_y = |s: f64| -> f64 {
        let c = s.clamp(min_score, max_score);
        155.0 - ((c - min_score) / (max_score - min_score)) * 125.0
    };
    let baseline_y = score_y(metrics.baseline_reading_avg);

    let endline_points: String = series
        .iter()
        .enumerate()
        .filter_map(|(i, pt)| {
            pt.endline_reading_score
                .map(|s| format!("{:.1},{:.1}", x_for(i), score_y(s)))
        })
        .collect::<Vec<_>>()
        .join(" ");

    let score_color = match metrics.outcome_delta_pct {
        Some(d) if d < 0.0 => "#DC2626",
        Some(_) => "#15803D",
        None => "#D97706",
    };

    view! {
        <div class="space-y-3">
            // Mini stat strip for selected center
            <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
                <div class="rounded-lg bg-slate-50 px-3 py-2 ring-1 ring-slate-200/70">
                    <span class="block text-[10px] font-semibold uppercase text-slate-500">"Enrolled"</span>
                    <span class="tabular-nums text-sm font-bold text-slate-900">
                        {format!("{} ({:+.1}%)", metrics.enrolled_students_latest, metrics.enrollment_delta_pct)}
                    </span>
                </div>
                <div class="rounded-lg bg-slate-50 px-3 py-2 ring-1 ring-slate-200/70">
                    <span class="block text-[10px] font-semibold uppercase text-slate-500">"Attendance"</span>
                    <span class="tabular-nums text-sm font-bold text-blue-800">
                        {format!("{:.1}%", metrics.attendance_rate_pct)}
                    </span>
                </div>
                <div class="rounded-lg bg-slate-50 px-3 py-2 ring-1 ring-slate-200/70">
                    <span class="block text-[10px] font-semibold uppercase text-slate-500">"Reading Score"</span>
                    <span class="tabular-nums text-sm font-bold text-slate-900">
                        {match (metrics.endline_reading_latest, metrics.outcome_delta_pct) {
                            (Some(end), Some(d)) => format!("{:.1} → {:.1} ({:+.1}%)", metrics.baseline_reading_avg, end, d),
                            _ => "DATA_GAP (NULL)".to_string(),
                        }}
                    </span>
                </div>
                <div class="rounded-lg bg-slate-50 px-3 py-2 ring-1 ring-slate-200/70">
                    <span class="block text-[10px] font-semibold uppercase text-slate-500">"Completeness"</span>
                    <span class="tabular-nums text-sm font-bold text-slate-900">
                        {format!("{:.1}%", metrics.data_completeness_pct)}
                    </span>
                </div>
            </div>

            <svg viewBox="0 0 420 185" class="w-full h-48" role="img" aria-label="8-week center telemetry chart">
                // Horizontal guide lines
                <line x1="36" y1="30" x2="386" y2="30" stroke="#E2E8F0" stroke-width="1" />
                <line x1="36" y1="92" x2="386" y2="92" stroke="#E2E8F0" stroke-dasharray="3 3" stroke-width="1" />
                <line x1="36" y1="155" x2="386" y2="155" stroke="#CBD5E1" stroke-width="1" />

                // Y-axis labels
                <text x="32" y="34" text-anchor="end" fill="#64748B" font-size="8">"100%"</text>
                <text x="32" y="95" text-anchor="end" fill="#64748B" font-size="8">"50%"</text>
                <text x="32" y="158" text-anchor="end" fill="#64748B" font-size="8">"0%"</text>

                // Enrolled bars (translucent background)
                {series.iter().enumerate().map(|(i, pt)| {
                    let x = x_for(i) - 10.0;
                    let h = ((pt.enrolled_students as f64 / (max_enrolled * 1.15)) * 120.0).max(6.0);
                    let y = 155.0 - h;
                    view! {
                        <rect
                            x=format!("{x:.1}")
                            y=format!("{y:.1}")
                            width="20"
                            height=format!("{h:.1}")
                            rx="3"
                            fill="#DBEAFE"
                        />
                        <text
                            x=format!("{:.1}", x_for(i))
                            y=format!("{:.1}", y - 3.0)
                            text-anchor="middle"
                            fill="#1E40AF"
                            font-size="7.5"
                            font-weight="600"
                        >
                            {pt.enrolled_students}
                        </text>
                    }
                }).collect_view()}

                // Baseline dashed line
                <line
                    x1="42"
                    y1=format!("{baseline_y:.1}")
                    x2="378"
                    y2=format!("{baseline_y:.1}")
                    stroke="#64748B"
                    stroke-dasharray="4 3"
                    stroke-width="1.25"
                />
                <text x="382" y=format!("{:.1}", baseline_y + 3.0) fill="#64748B" font-size="7.5">
                    {format!("Base {:.0}", metrics.baseline_reading_avg)}
                </text>

                // Attendance polyline
                <polyline
                    fill="none"
                    stroke="#2563EB"
                    stroke-width="2.5"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    points=att_points
                />

                // Endline reading score polyline
                {(!endline_points.is_empty()).then(|| view! {
                    <polyline
                        fill="none"
                        stroke=score_color
                        stroke-width="2.5"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        points=endline_points
                    />
                })}

                // Weekly dots + X labels + NULL gap indicators
                {series.iter().enumerate().map(|(i, pt)| {
                    let x = x_for(i);
                    let ay = 155.0 - (pt.attendance_rate_pct.clamp(0.0, 100.0) / 100.0) * 125.0;
                    view! {
                        <circle cx=format!("{x:.1}") cy=format!("{ay:.1}") r="3.2" fill="#2563EB" stroke="#FFFFFF" stroke-width="1" />
                        {match pt.endline_reading_score {
                            Some(s) => {
                                let sy = score_y(s);
                                view! {
                                    <circle cx=format!("{x:.1}") cy=format!("{sy:.1}") r="3.5" fill=score_color stroke="#FFFFFF" stroke-width="1" />
                                }.into_any()
                            }
                            None => view! {
                                <g>
                                    <circle cx=format!("{x:.1}") cy=format!("{baseline_y:.1}") r="4" fill="#FFFBEB" stroke="#D97706" stroke-width="1.5" stroke-dasharray="2 1" />
                                    <text x=format!("{x:.1}") y="23" text-anchor="middle" fill="#B45309" font-size="7" font-weight="700">
                                        "NULL"
                                    </text>
                                </g>
                            }.into_any(),
                        }}
                        <text x=format!("{x:.1}") y="172" text-anchor="middle" fill="#475569" font-size="8.5" font-weight="600">
                            {format!("W{}", pt.week)}
                        </text>
                    }
                }).collect_view()}
            </svg>
        </div>
    }
}

#[component]
fn CentreComparisonBars(
    metrics: Vec<CenterMetrics>,
    selected_name: String,
    on_select: Callback<String>,
) -> impl IntoView {
    view! {
        <div class="relative space-y-3">
            // 75% threshold vertical marker on right bar area
            {metrics.into_iter().map(|m| {
                let is_sel = m.center_name == selected_name;
                let row_cls = if is_sel {
                    "cursor-pointer rounded-lg border border-blue-200 bg-blue-50/40 p-2.5 transition"
                } else {
                    "cursor-pointer rounded-lg border border-slate-100 bg-slate-50/50 p-2.5 hover:border-slate-200 transition"
                };
                let comp_bar = if m.data_completeness_pct < 75.0 {
                    "bg-amber-500"
                } else {
                    "bg-emerald-600"
                };
                let name_click = m.center_name.clone();
                let att_w = m.attendance_rate_pct.clamp(0.0, 100.0);
                let comp_w = m.data_completeness_pct.clamp(0.0, 100.0);

                view! {
                    <div class=row_cls on:click=move |_| on_select.run(name_click.clone())>
                        <div class="flex items-center justify-between text-xs mb-1.5">
                            <span class="font-bold text-slate-900">{m.center_name.clone()}</span>
                            <div class="flex items-center gap-3 tabular-nums text-[11px]">
                                <span class="text-blue-800 font-semibold">{format!("Att {:.1}%", m.attendance_rate_pct)}</span>
                                <span class="text-slate-700 font-semibold">{format!("Comp {:.1}%", m.data_completeness_pct)}</span>
                            </div>
                        </div>
                        <div class="space-y-1.5 relative">
                            // 75% threshold line
                            <div class="pointer-events-none absolute top-0 bottom-0 left-[75%] z-10 border-l border-dashed border-amber-700/70"></div>
                            <div class="h-2 w-full overflow-hidden rounded-full bg-slate-200/70">
                                <div class="h-full rounded-full bg-blue-600" style=format!("width: {att_w:.1}%")></div>
                            </div>
                            <div class="h-2 w-full overflow-hidden rounded-full bg-slate-200/70">
                                <div class=format!("h-full rounded-full {comp_bar}") style=format!("width: {comp_w:.1}%")></div>
                            </div>
                        </div>
                    </div>
                }
            }).collect_view()}
        </div>
    }
}

#[component]
fn CoverageHeatmap(
    metrics: Vec<CenterMetrics>,
    messages: Vec<WhatsAppMessage>,
    selected_name: String,
    on_select: Callback<String>,
) -> impl IntoView {
    let max_week = metrics
        .iter()
        .flat_map(|m| m.weekly_series.iter().map(|w| w.week))
        .max()
        .unwrap_or(8);

    view! {
        <div class="space-y-3">
            <div class="overflow-x-auto">
                <table class="w-full text-left text-xs">
                    <thead>
                        <tr class="text-[10px] font-bold uppercase text-slate-500">
                            <th class="py-1.5 pr-2">"Centre"</th>
                            {(1..=max_week).map(|w| view! {
                                <th class="px-1 py-1.5 text-center tabular-nums">{format!("W{w}")}</th>
                            }).collect_view()}
                        </tr>
                    </thead>
                    <tbody class="divide-y divide-slate-100">
                        {metrics.into_iter().map(|m| {
                            let wa_weeks: HashSet<u32> = messages
                                .iter()
                                .filter(|msg| {
                                    msg.center_mentioned
                                        .as_ref()
                                        .map(|c| c.eq_ignore_ascii_case(&m.center_name))
                                        .unwrap_or(false)
                                })
                                .filter_map(|msg| msg.week_index)
                                .collect();
                            let is_sel = m.center_name == selected_name;
                            let name_click = m.center_name.clone();
                            let row_bg = if is_sel { "bg-blue-50/50" } else { "" };

                            view! {
                                <tr class=row_bg>
                                    <td class="py-2 pr-2 font-semibold text-slate-800">
                                        <button
                                            type="button"
                                            on:click=move |_| on_select.run(name_click.clone())
                                            class="cursor-pointer hover:text-blue-800 hover:underline"
                                        >
                                            {m.center_name.clone()}
                                        </button>
                                    </td>
                                    {(1..=max_week).map(|w| {
                                        let pt = m.weekly_series.iter().find(|p| p.week == w);
                                        let has_score = pt.and_then(|p| p.endline_reading_score).is_some();
                                        let has_wa = wa_weeks.contains(&w);
                                        let (cell_cls, symbol, title) = match (has_score, has_wa) {
                                            (true, true) => ("bg-emerald-100 text-emerald-900 border-emerald-200", "✓", "Score + WhatsApp logged"),
                                            (true, false) => ("bg-blue-50 text-blue-800 border-blue-200", "C", "CSV score logged; missing WhatsApp note"),
                                            (false, true) => ("bg-amber-100 text-amber-900 border-amber-300", "N", "Endline score NULL; WhatsApp note present"),
                                            (false, false) => ("bg-red-100 text-red-900 border-red-300", "!", "Missing both endline score & WhatsApp note"),
                                        };
                                        view! {
                                            <td class="p-1 text-center">
                                                <span
                                                    title=title
                                                    class=format!("inline-flex h-6 w-6 items-center justify-center rounded-md border text-[10px] font-bold {cell_cls}")
                                                >
                                                    {symbol}
                                                </span>
                                            </td>
                                        }
                                    }).collect_view()}
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>

            <div class="flex flex-wrap gap-3 border-t border-slate-100 pt-2.5 text-[10px] font-semibold text-slate-600">
                <span class="inline-flex items-center gap-1">
                    <span class="inline-flex h-4 w-4 items-center justify-center rounded border border-emerald-200 bg-emerald-100 text-emerald-900">"✓"</span>
                    "Score + Note"
                </span>
                <span class="inline-flex items-center gap-1">
                    <span class="inline-flex h-4 w-4 items-center justify-center rounded border border-blue-200 bg-blue-50 text-blue-800">"C"</span>
                    "No WhatsApp Note"
                </span>
                <span class="inline-flex items-center gap-1">
                    <span class="inline-flex h-4 w-4 items-center justify-center rounded border border-amber-300 bg-amber-100 text-amber-900">"N"</span>
                    "Endline NULL"
                </span>
                <span class="inline-flex items-center gap-1">
                    <span class="inline-flex h-4 w-4 items-center justify-center rounded border border-red-300 bg-red-100 text-red-900">"!"</span>
                    "Missing Both"
                </span>
            </div>
        </div>
    }
}

fn hub_tab_cls(active: bool) -> &'static str {
    if active {
        "cursor-pointer rounded-lg bg-white px-3 py-1.5 text-xs font-bold text-blue-900 shadow-2xs transition"
    } else {
        "cursor-pointer rounded-lg px-3 py-1.5 text-xs font-semibold text-slate-600 transition hover:text-slate-900"
    }
}

fn filter_pill_cls(active: bool) -> &'static str {
    if active {
        "cursor-pointer rounded-full bg-blue-800 px-3 py-1 text-xs font-semibold text-white"
    } else {
        "cursor-pointer rounded-full border border-slate-200 bg-white px-3 py-1 text-xs font-medium text-slate-700 hover:bg-slate-50"
    }
}

fn center_dot_class(m: &CenterMetrics) -> &'static str {
    if m.has_flag(RuleFlag::DataGap) {
        "bg-amber-500"
    } else if m.has_flag(RuleFlag::DivergenceRisk) {
        "bg-red-600"
    } else if m.has_flag(RuleFlag::DropoffRisk) {
        "bg-amber-600"
    } else if m.has_flag(RuleFlag::PositiveOutlier) {
        "bg-emerald-600"
    } else {
        "bg-blue-600"
    }
}
