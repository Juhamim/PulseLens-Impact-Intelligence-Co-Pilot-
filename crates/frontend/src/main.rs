mod api;
mod components;

use leptos::prelude::*;
use leptos::task::spawn_local;
use shared::{
    sample_data::{SAMPLE_METRICS_CSV, SAMPLE_NGO_NAME, SAMPLE_WHATSAPP_TXT},
    AnalysisRun, AnalyzeRequest, AskRequest, ChatTurn,
};

use api::{analyze_program, ask_program, check_health, ApiOriginMode};
use components::{
    analytics_charts::AnalyticsCharts,
    ask_drawer::AskDrawer,
    data_gaps_panel::DataGapsPanel,
    decision_cards::DecisionCards,
    header::Header,
    kpi_strip::KpiStrip,
    landing_hero::LandingHero,
    upload_modal::UploadModal,
};

#[component]
fn App() -> impl IntoView {
    let (run, set_run) = signal(Option::<AnalysisRun>::None);
    let (api_mode, set_api_mode) = signal(Option::<ApiOriginMode>::None);
    let (is_loading, set_is_loading) = signal(false);
    let (is_asking, set_is_asking) = signal(false);
    let (error_msg, set_error_msg) = signal(Option::<String>::None);
    let (ask_error, set_ask_error) = signal(Option::<String>::None);
    let (upload_open, set_upload_open) = signal(false);
    let (ask_open, set_ask_open) = signal(false);

    Effect::new(move |_| {
        spawn_local(async move {
            if let Some((_health, mode)) = check_health().await {
                set_api_mode.set(Some(mode));
            }
        });
    });

    let run_analysis = Callback::new(move |req: AnalyzeRequest| {
        if is_loading.get_untracked() {
            return;
        }
        set_is_loading.set(true);
        set_error_msg.set(None);
        spawn_local(async move {
            match analyze_program(req).await {
                Ok((analysis_run, mode)) => {
                    set_run.set(Some(analysis_run));
                    set_api_mode.set(Some(mode));
                    set_upload_open.set(false);
                }
                Err(err) => {
                    set_error_msg.set(Some(err));
                }
            }
            set_is_loading.set(false);
        });
    });

    let handle_load_sample = Callback::new(move |_: ()| {
        run_analysis.run(AnalyzeRequest {
            ngo_name: SAMPLE_NGO_NAME.to_string(),
            csv_data: SAMPLE_METRICS_CSV.to_string(),
            whatsapp_notes: SAMPLE_WHATSAPP_TXT.to_string(),
            use_sample: true,
        });
    });

    let handle_ask = Callback::new(move |question: String| {
        let Some(current_run) = run.get_untracked() else {
            return;
        };
        let mode = api_mode
            .get_untracked()
            .unwrap_or(ApiOriginMode::OfflinePreview);
        set_is_asking.set(true);
        set_ask_error.set(None);

        let run_id = current_run.run_id.clone();
        let q_clone = question.clone();
        spawn_local(async move {
            match ask_program(
                AskRequest {
                    run_id: run_id.clone(),
                    question: q_clone.clone(),
                },
                mode,
            )
            .await
            {
                Ok(resp) => {
                    set_run.update(|maybe_run| {
                        if let Some(r) = maybe_run {
                            r.chat_history.push(ChatTurn {
                                question: q_clone,
                                answer: resp.answer,
                                citations: resp.citations,
                                refused_due_to_data_gap: resp.refused_due_to_data_gap,
                                timestamp: "Now".to_string(),
                            });
                        }
                    });
                }
                Err(err) => {
                    set_ask_error.set(Some(err));
                }
            }
            set_is_asking.set(false);
        });
    });

    view! {
        <div class="relative min-h-screen overflow-x-hidden text-slate-900 selection:bg-blue-200 selection:text-blue-900">
            {/* Background decorative blobs */}
            <div class="blob blob-1" aria-hidden="true"></div>
            <div class="blob blob-2" aria-hidden="true"></div>
            <div class="blob blob-3" aria-hidden="true"></div>

            <div class="relative z-10 min-h-screen">
                <Header
                run=run
                api_mode=api_mode
                is_loading=is_loading
                on_load_sample=handle_load_sample
                on_open_upload=Callback::new(move |_| set_upload_open.set(true))
                on_open_ask=Callback::new(move |_| set_ask_open.set(true))
            />

            <main class="mx-auto max-w-7xl px-4 py-6 sm:px-6 lg:px-8">
                {move || error_msg.get().map(|err| view! {
                    <div
                        role="alert"
                        class="mb-6 flex items-start justify-between gap-3 rounded-xl border border-red-200 bg-red-50 p-4 text-sm text-red-900 shadow-2xs"
                    >
                        <div class="flex items-start gap-2.5">
                            <svg class="mt-0.5 h-5 w-5 shrink-0 text-red-600" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                                <circle cx="12" cy="12" r="10" />
                                <line x1="12" y1="8" x2="12" y2="12" />
                                <line x1="12" y1="16" x2="12.01" y2="16" />
                            </svg>
                            <span>{err}</span>
                        </div>
                        <button
                            type="button"
                            aria-label="Dismiss error"
                            on:click=move |_| set_error_msg.set(None)
                            class="cursor-pointer rounded p-1 text-red-700 hover:bg-red-100"
                        >
                            "Dismiss"
                        </button>
                    </div>
                })}

                <Show
                    when=move || run.get().is_some()
                    fallback=move || view! {
                        <LandingHero
                            is_loading=is_loading
                            on_load_sample=handle_load_sample
                            on_open_upload=Callback::new(move |_| set_upload_open.set(true))
                        />
                    }
                >
                    <div class="space-y-6">
                        <KpiStrip run=run />
                        <AnalyticsCharts run=run />

                        <div class="grid grid-cols-1 gap-6 lg:grid-cols-12">
                            <div class="lg:col-span-4 lg:order-2">
                                <div class="lg:sticky lg:top-24">
                                    <DataGapsPanel run=run />
                                </div>
                            </div>
                            <div class="lg:col-span-8 lg:order-1">
                                <DecisionCards run=run />
                            </div>
                        </div>
                    </div>
                </Show>
            </main>

            <UploadModal
                is_open=upload_open
                is_loading=is_loading
                on_close=Callback::new(move |_| set_upload_open.set(false))
                on_submit=run_analysis
            />

            <AskDrawer
                is_open=ask_open
                is_asking=is_asking
                run=run
                ask_error=ask_error
                on_close=Callback::new(move |_| set_ask_open.set(false))
                on_ask=handle_ask
            />
            </div>
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
