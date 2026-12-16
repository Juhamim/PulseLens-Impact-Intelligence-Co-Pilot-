use leptos::prelude::*;
use shared::AnalysisRun;

use crate::api::ApiOriginMode;

#[component]
pub fn Header(
    run: ReadSignal<Option<AnalysisRun>>,
    api_mode: ReadSignal<Option<ApiOriginMode>>,
    is_loading: ReadSignal<bool>,
    on_load_sample: Callback<()>,
    on_open_upload: Callback<()>,
    on_open_ask: Callback<()>,
) -> impl IntoView {
    view! {
        <header class="sticky top-0 z-30 border-b border-slate-200 bg-white/95 backdrop-blur">
            <div class="mx-auto flex max-w-7xl flex-wrap items-center justify-between gap-4 px-4 py-3.5 sm:px-6 lg:px-8">
                <div class="flex items-center gap-3">
                    <div class="flex h-10 w-10 items-center justify-center rounded-xl bg-blue-800 text-white shadow-sm">
                        <svg
                            class="h-5 w-5"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="2"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            aria-hidden="true"
                        >
                            <path d="M3 12h4l3-7 4 14 3-7h4" />
                        </svg>
                    </div>
                    <div>
                        <div class="flex flex-wrap items-center gap-2">
                            <h1 class="text-lg font-bold tracking-tight text-slate-900 sm:text-xl">
                                "PulseLens"
                            </h1>
                            <span class="rounded-full border border-blue-200 bg-blue-50 px-2.5 py-0.5 text-xs font-semibold text-blue-800">
                                "Impact Intelligence Co-Pilot"
                            </span>
                        </div>
                        <div class="mt-0.5 flex flex-wrap items-center gap-2 text-xs text-slate-500">
                            {move || match run.get() {
                                Some(r) => view! {
                                    <span class="font-medium text-slate-700">{r.ngo_name}</span>
                                    <span aria-hidden="true">"·"</span>
                                    <span class="tabular-nums">{format!("Run {}", r.run_id)}</span>
                                }.into_any(),
                                None => view! {
                                    <span>"Deterministic Rust Analytics + Verbatim Field Citations"</span>
                                }.into_any(),
                            }}
                            {move || api_mode.get().map(|mode| {
                                let badge_cls = match mode {
                                    ApiOriginMode::LiveRemote => "border-emerald-200 bg-emerald-50 text-emerald-800",
                                    ApiOriginMode::LocalBackend => "border-blue-200 bg-blue-50 text-blue-800",
                                    ApiOriginMode::OfflinePreview => "border-amber-200 bg-amber-50 text-amber-800",
                                };
                                view! {
                                    <span class=format!("rounded-md border px-2 py-0.5 text-[11px] font-medium {badge_cls}")>
                                        {mode.label()}
                                    </span>
                                }
                            })}
                        </div>
                    </div>
                </div>

                <div class="flex flex-wrap items-center gap-2.5">
                    <button
                        type="button"
                        disabled=move || is_loading.get()
                        on:click=move |_| on_load_sample.run(())
                        class="inline-flex cursor-pointer items-center gap-2 rounded-lg bg-blue-800 px-3.5 py-2 text-sm font-semibold text-white shadow-sm transition hover:bg-blue-900 focus:outline-none focus:ring-2 focus:ring-blue-600 focus:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-60"
                    >
                        <Show
                            when=move || is_loading.get()
                            fallback=|| view! {
                                <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                                    <polygon points="5 3 19 12 5 21 5 3" />
                                </svg>
                            }
                        >
                            <svg class="h-4 w-4 animate-spin" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                                <circle cx="12" cy="12" r="10" stroke-opacity="0.25" />
                                <path d="M12 2a10 10 0 0 1 10 10" />
                            </svg>
                        </Show>
                        <span>"Load Sample NGO Data"</span>
                    </button>

                    <button
                        type="button"
                        disabled=move || is_loading.get()
                        on:click=move |_| on_open_upload.run(())
                        class="inline-flex cursor-pointer items-center gap-2 rounded-lg border border-slate-300 bg-white px-3.5 py-2 text-sm font-semibold text-slate-700 shadow-xs transition hover:bg-slate-50 focus:outline-none focus:ring-2 focus:ring-blue-600 focus:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-60"
                    >
                        <svg class="h-4 w-4 text-slate-600" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
                            <polyline points="17 8 12 3 7 8" />
                            <line x1="12" y1="3" x2="12" y2="15" />
                        </svg>
                        <span>"Upload Custom Data"</span>
                    </button>

                    <button
                        type="button"
                        disabled=move || run.get().is_none()
                        on:click=move |_| on_open_ask.run(())
                        class="inline-flex cursor-pointer items-center gap-2 rounded-lg border border-blue-200 bg-blue-50 px-3.5 py-2 text-sm font-semibold text-blue-900 transition hover:bg-blue-100 focus:outline-none focus:ring-2 focus:ring-blue-600 focus:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50"
                    >
                        <svg class="h-4 w-4 text-blue-800" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                            <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" />
                        </svg>
                        <span>"Ask Your Programme"</span>
                        {move || run.get().and_then(|r| {
                            let count = r.chat_history.len();
                            if count > 0 {
                                Some(view! {
                                    <span class="tabular-nums rounded-full bg-blue-800 px-1.5 py-0.5 text-[11px] font-bold text-white">
                                        {count}
                                    </span>
                                })
                            } else {
                                None
                            }
                        })}
                    </button>
                </div>
            </div>
        </header>
    }
}
