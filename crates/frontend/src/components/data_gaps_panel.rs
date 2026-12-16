use leptos::prelude::*;
use shared::AnalysisRun;

#[component]
pub fn DataGapsPanel(run: ReadSignal<Option<AnalysisRun>>) -> impl IntoView {
    view! {
        {move || run.get().map(|data| {
            let gaps = data.findings.data_gaps.clone();
            let centers_with_missing_notes: Vec<(String, Vec<u32>, usize)> = data
                .deterministic_metrics
                .iter()
                .filter(|c| !c.missing_whatsapp_weeks.is_empty())
                .map(|c| {
                    (
                        c.center_name.clone(),
                        c.missing_whatsapp_weeks.clone(),
                        c.weekly_series.len().max(8),
                    )
                })
                .collect();

            let has_gaps = !gaps.is_empty();
            let panel_border = if has_gaps {
                "border-amber-300/80 border-l-4 border-l-amber-600 bg-gradient-to-br from-amber-50/80 to-white"
            } else {
                "border-emerald-200/80 border-l-4 border-l-emerald-600 bg-gradient-to-br from-emerald-50/70 to-white"
            };

            view! {
                <aside
                    role="region"
                    aria-label="Data Gaps and Limitations"
                    class=format!("rounded-2xl border p-5 glass-panel shadow-3d fade-in {panel_border}")
                >
                    <div class="flex items-start justify-between gap-3">
                        <div class="flex items-center gap-2.5">
                            {if has_gaps {
                                view! {
                                    <div class="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-amber-100 text-amber-800 shadow-2xs">
                                        <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                                            <path d="M10.29 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z" />
                                            <line x1="12" y1="9" x2="12" y2="13" />
                                            <line x1="12" y1="17" x2="12.01" y2="17" />
                                        </svg>
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <div class="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-emerald-100 text-emerald-800 shadow-2xs">
                                        <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                                            <path d="M22 11.08V12a10 10 0 1 1-5.93-9.14" />
                                            <polyline points="22 4 12 14.01 9 11.01" />
                                        </svg>
                                    </div>
                                }.into_any()
                            }}
                            <div>
                                <h2 class="text-base font-bold text-slate-900">
                                    "Data Gaps & Limitations"
                                </h2>
                                <p class="text-xs text-slate-600">
                                    "Always visible · Zero-overclaiming guardrail"
                                </p>
                            </div>
                        </div>
                        <span class="tabular-nums rounded-full bg-white px-2.5 py-1 text-xs font-bold text-slate-800 ring-1 ring-slate-200 shadow-2xs">
                            {format!("{} Flagged", gaps.len())}
                        </span>
                    </div>

                    // 1. Centers excluded from impact claims
                    <div class="mt-4 space-y-3">
                        <h3 class="text-xs font-bold uppercase tracking-wider text-slate-600">
                            "Excluded Assessment Centres"
                        </h3>
                        {if gaps.is_empty() {
                            view! {
                                <div class="rounded-xl border border-emerald-200 bg-white p-3.5 text-xs text-emerald-900">
                                    "All centres meet the >=75% assessment completeness and >=10 student thresholds."
                                </div>
                            }.into_any()
                        } else {
                            gaps.into_iter().map(|gap| {
                                view! {
                                    <div class="rounded-xl border border-amber-200 bg-white p-4 shadow-2xs">
                                        <div class="flex items-center justify-between gap-2">
                                            <span class="text-sm font-bold text-slate-900">
                                                {gap.center_name}
                                            </span>
                                            <span class="badge-3d bg-amber-100 text-amber-900 border-amber-300">
                                                "DATA_GAP"
                                            </span>
                                        </div>
                                        <p class="tabular-nums mt-2 text-xs font-semibold text-amber-800">
                                            {gap.missing_metric}
                                        </p>
                                        <p class="mt-1.5 text-xs leading-relaxed text-slate-600">
                                            {gap.impact_on_analysis}
                                        </p>
                                        <div class="mt-3 rounded-lg bg-amber-50/70 p-2.5 text-xs text-slate-800 ring-1 ring-amber-200/70">
                                            <span class="font-bold text-amber-950">"Collect Next: "</span>
                                            <span>{gap.next_step}</span>
                                        </div>
                                    </div>
                                }
                            }).collect_view().into_any()
                        }}
                    </div>

                    // 2. Missing WhatsApp updates by week with mini week badges
                    <div class="mt-5 border-t border-amber-200/80 pt-4">
                        <div class="flex items-center justify-between">
                            <h3 class="text-xs font-bold uppercase tracking-wider text-slate-600">
                                "Missing WhatsApp Updates"
                            </h3>
                            <span class="tabular-nums text-xs font-semibold text-slate-700">
                                {format!("{} week-logs", data.summary.missing_whatsapp_updates_count)}
                            </span>
                        </div>
                        {if centers_with_missing_notes.is_empty() {
                            view! {
                                <p class="mt-2 text-xs text-slate-600">
                                    "Facilitator field notes received for every centre week."
                                </p>
                            }.into_any()
                        } else {
                            view! {
                                <ul class="mt-2.5 space-y-2">
                                    {centers_with_missing_notes.into_iter().map(|(center, weeks, total_wks)| {
                                        view! {
                                            <li class="rounded-xl bg-white px-3 py-2.5 text-xs ring-1 ring-slate-200 shadow-2xs">
                                                <div class="flex items-center justify-between gap-2 mb-1.5">
                                                    <span class="font-bold text-slate-800">{center}</span>
                                                    <span class="tabular-nums text-[11px] font-semibold text-amber-800">
                                                        {format!("{} missing", weeks.len())}
                                                    </span>
                                                </div>
                                                <div class="flex flex-wrap gap-1">
                                                    {(1..=total_wks as u32).map(|w| {
                                                        let is_missing = weeks.contains(&w);
                                                        let cls = if is_missing {
                                                            "bg-amber-100 text-amber-900 border-amber-300"
                                                        } else {
                                                            "bg-emerald-50 text-emerald-700 border-emerald-200"
                                                        };
                                                        view! {
                                                            <span class=format!("tabular-nums rounded border px-1.5 py-0.5 text-[10px] font-bold {cls}")>
                                                                {format!("W{w}")}
                                                            </span>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </li>
                                        }
                                    }).collect_view()}
                                </ul>
                            }.into_any()
                        }}
                    </div>
                </aside>
            }
        })}
    }
}
