use leptos::prelude::*;
use shared::{sample_data::sample_suggested_questions, AnalysisRun};
use web_sys::KeyboardEvent;

#[component]
pub fn AskDrawer(
    is_open: ReadSignal<bool>,
    is_asking: ReadSignal<bool>,
    run: ReadSignal<Option<AnalysisRun>>,
    ask_error: ReadSignal<Option<String>>,
    on_close: Callback<()>,
    on_ask: Callback<String>,
) -> impl IntoView {
    let question_input = RwSignal::new(String::new());

    let submit_question = move |q: String| {
        let trimmed = q.trim().to_string();
        if trimmed.is_empty() || is_asking.get() {
            return;
        }
        question_input.set(String::new());
        on_ask.run(trimmed);
    };

    let handle_form_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        submit_question(question_input.get());
    };

    let handle_keydown = move |ev: KeyboardEvent| {
        if ev.key() == "Escape" {
            on_close.run(());
        }
    };

    view! {
        <Show when=move || is_open.get()>
            <div
                class="fixed inset-0 z-50 flex justify-end bg-slate-950/40 backdrop-blur-xs"
                role="dialog"
                aria-modal="true"
                aria-label="Ask Your Programme"
                on:keydown=handle_keydown
            >
                <div class="flex h-full w-full max-w-lg flex-col border-l border-slate-200 bg-white shadow-2xl">
                    // Drawer Header
                    <div class="flex items-start justify-between gap-3 border-b border-slate-200 px-5 py-4">
                        <div>
                            <h2 class="text-base font-bold text-slate-900">
                                "Ask Your Programme"
                            </h2>
                            <p class="mt-0.5 text-xs text-slate-600">
                                "Grounded Q&A citing verified metrics and verbatim WhatsApp logs only."
                            </p>
                        </div>
                        <button
                            type="button"
                            aria-label="Close Ask Your Programme drawer"
                            on:click=move |_| on_close.run(())
                            class="cursor-pointer rounded-lg p-1.5 text-slate-500 hover:bg-slate-100 hover:text-slate-900"
                        >
                            <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                                <line x1="18" y1="6" x2="6" y2="18" />
                                <line x1="6" y1="6" x2="18" y2="18" />
                            </svg>
                        </button>
                    </div>

                    // Suggested One-Click Prompt Chips
                    <div class="border-b border-slate-100 bg-slate-50/70 px-5 py-3">
                        <p class="text-[11px] font-bold uppercase tracking-wider text-slate-500">
                            "Suggested Verification Questions"
                        </p>
                        <div class="mt-2 flex flex-wrap gap-2">
                            {sample_suggested_questions().iter().map(|q| {
                                let q_str = (*q).to_string();
                                let q_click = q_str.clone();
                                view! {
                                    <button
                                        type="button"
                                        disabled=move || is_asking.get()
                                        on:click=move |_| submit_question(q_click.clone())
                                        class="cursor-pointer rounded-full border border-blue-200 bg-white px-3 py-1 text-left text-xs font-medium text-blue-900 transition hover:bg-blue-50 disabled:opacity-50"
                                    >
                                        {q_str}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>

                    // Chat History Feed
                    <div class="flex-1 space-y-4 overflow-y-auto px-5 py-4">
                        {move || ask_error.get().map(|err| view! {
                            <div role="alert" class="rounded-lg border border-red-200 bg-red-50 p-3 text-xs font-medium text-red-800">
                                {err}
                            </div>
                        })}

                        {move || match run.get() {
                            Some(data) if !data.chat_history.is_empty() => {
                                data.chat_history.into_iter().map(|turn| {
                                    let answer_box_cls = if turn.refused_due_to_data_gap {
                                        "rounded-xl border border-amber-300 bg-amber-50/70 p-3.5"
                                    } else {
                                        "rounded-xl border border-slate-200 bg-slate-50 p-3.5"
                                    };
                                    view! {
                                        <div class="space-y-2.5">
                                            <div class="flex justify-end">
                                                <div class="max-w-[85%] rounded-xl bg-blue-800 px-3.5 py-2.5 text-sm text-white shadow-2xs">
                                                    {turn.question}
                                                </div>
                                            </div>
                                            <div class=answer_box_cls>
                                                {if turn.refused_due_to_data_gap {
                                                    view! {
                                                        <div class="mb-2 inline-flex items-center gap-1.5 rounded-md bg-amber-100 px-2 py-0.5 text-[11px] font-bold text-amber-900">
                                                            <span>"DATA_GAP SAFEGUARD · IMPACT CLAIM REFUSED"</span>
                                                        </div>
                                                    }.into_any()
                                                } else {
                                                    view! { <span></span> }.into_any()
                                                }}
                                                <p class="text-sm leading-relaxed text-slate-900">
                                                    {turn.answer}
                                                </p>
                                                {if !turn.citations.is_empty() {
                                                    view! {
                                                        <div class="mt-2.5 space-y-1.5 border-t border-slate-200/80 pt-2">
                                                            <p class="text-[10px] font-bold uppercase tracking-wider text-slate-500">
                                                                "Grounded Evidence"
                                                            </p>
                                                            {turn.citations.into_iter().map(|c| {
                                                                let label = match (c.date, c.sender) {
                                                                    (Some(d), Some(s)) => format!("{} · {} · {}", c.source, d, s),
                                                                    (Some(d), None) => format!("{} · {}", c.source, d),
                                                                    _ => c.source,
                                                                };
                                                                view! {
                                                                    <div class="rounded bg-white px-2.5 py-1.5 text-xs text-slate-700 ring-1 ring-slate-200/80">
                                                                        <span class="font-semibold text-blue-900">{format!("[{label}] ")}</span>
                                                                        <span>{c.detail}</span>
                                                                    </div>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    }.into_any()
                                                } else {
                                                    view! { <div></div> }.into_any()
                                                }}
                                            </div>
                                        </div>
                                    }
                                }).collect_view().into_any()
                            }
                            _ => view! {
                                <div class="rounded-xl border border-dashed border-slate-300 bg-slate-50/70 p-6 text-center">
                                    <p class="text-sm font-semibold text-slate-700">
                                        "Ask a follow-up question about this analysis run"
                                    </p>
                                    <p class="mt-1 text-xs text-slate-500">
                                        "Try clicking \"Can we report Baner's results to funders?\" above to test the Zero-Overclaiming guardrail."
                                    </p>
                                </div>
                            }.into_any(),
                        }}

                        <Show when=move || is_asking.get()>
                            <div class="flex items-center gap-2 rounded-lg border border-blue-200 bg-blue-50 px-3 py-2 text-xs font-medium text-blue-900">
                                <svg class="h-4 w-4 animate-spin" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                                    <circle cx="12" cy="12" r="10" stroke-opacity="0.25" />
                                    <path d="M12 2a10 10 0 0 1 10 10" />
                                </svg>
                                <span>"Checking verified run metrics and WhatsApp citations..."</span>
                            </div>
                        </Show>
                    </div>

                    // Question Input Form
                    <form on:submit=handle_form_submit class="border-t border-slate-200 bg-white p-4">
                        <div class="flex gap-2">
                            <input
                                type="text"
                                prop:value=move || question_input.get()
                                on:input=move |ev| question_input.set(event_target_value(&ev))
                                disabled=move || is_asking.get() || run.get().is_none()
                                placeholder="Ask about a center, drop-off, or missing data..."
                                class="flex-1 rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-blue-600 focus:outline-none focus:ring-2 focus:ring-blue-600/20 disabled:bg-slate-50"
                            />
                            <button
                                type="submit"
                                disabled=move || is_asking.get() || question_input.get().trim().is_empty() || run.get().is_none()
                                class="cursor-pointer rounded-lg bg-blue-800 px-4 py-2 text-sm font-semibold text-white hover:bg-blue-900 disabled:cursor-not-allowed disabled:opacity-50"
                            >
                                "Ask"
                            </button>
                        </div>
                    </form>
                </div>
            </div>
        </Show>
    }
}
