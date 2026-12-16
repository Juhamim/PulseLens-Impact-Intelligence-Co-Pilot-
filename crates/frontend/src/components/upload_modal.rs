use js_sys::Function;
use leptos::prelude::*;
use shared::{
    sample_data::{SAMPLE_METRICS_CSV, SAMPLE_NGO_NAME, SAMPLE_WHATSAPP_TXT},
    AnalyzeRequest,
};
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::{Event, FileReader, HtmlInputElement, KeyboardEvent, ProgressEvent};

#[component]
pub fn UploadModal(
    is_open: ReadSignal<bool>,
    is_loading: ReadSignal<bool>,
    on_close: Callback<()>,
    on_submit: Callback<AnalyzeRequest>,
) -> impl IntoView {
    let ngo_name = RwSignal::new(String::from("My NGO Programme"));
    let csv_text = RwSignal::new(String::new());
    let whatsapp_text = RwSignal::new(String::new());
    let validation_error = RwSignal::new(Option::<String>::None);

    let fill_sample = move |_| {
        ngo_name.set(SAMPLE_NGO_NAME.to_string());
        csv_text.set(SAMPLE_METRICS_CSV.to_string());
        whatsapp_text.set(SAMPLE_WHATSAPP_TXT.to_string());
        validation_error.set(None);
    };

    let handle_csv_file = move |ev: Event| {
        read_selected_text_file(ev, csv_text, validation_error);
    };

    let handle_txt_file = move |ev: Event| {
        read_selected_text_file(ev, whatsapp_text, validation_error);
    };

    let handle_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let ngo = ngo_name.get().trim().to_string();
        let csv = csv_text.get().trim().to_string();
        let notes = whatsapp_text.get().trim().to_string();

        if ngo.is_empty() {
            validation_error.set(Some("Please enter your NGO or programme name.".into()));
            return;
        }
        if csv.is_empty() {
            validation_error.set(Some(
                "Please upload or paste your programme tracking CSV.".into(),
            ));
            return;
        }
        let first_line = csv.lines().next().unwrap_or("").to_lowercase();
        if !first_line.contains("center_name") || !first_line.contains("enrolled_students") {
            validation_error.set(Some(
                "CSV header must include center_id, center_name, week, sessions_held, enrolled_students, avg_attendance, baseline_reading_score, endline_reading_score, assessments_completed.".into(),
            ));
            return;
        }
        if notes.is_empty() {
            validation_error.set(Some(
                "Please upload or paste facilitator WhatsApp notes.".into(),
            ));
            return;
        }

        validation_error.set(None);
        on_submit.run(AnalyzeRequest {
            ngo_name: ngo,
            csv_data: csv,
            whatsapp_notes: notes,
            use_sample: false,
        });
    };

    let handle_keydown = move |ev: KeyboardEvent| {
        if ev.key() == "Escape" && !is_loading.get() {
            on_close.run(());
        }
    };

    view! {
        <Show when=move || is_open.get()>
            <div
                class="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/50 p-4 backdrop-blur-xs"
                role="dialog"
                aria-modal="true"
                aria-labelledby="upload-modal-title"
                on:keydown=handle_keydown
            >
                <div class="max-h-[92vh] w-full max-w-3xl overflow-y-auto rounded-2xl border border-slate-200 bg-white p-6 shadow-2xl">
                    <div class="flex items-start justify-between gap-4 border-b border-slate-200 pb-4">
                        <div>
                            <h2 id="upload-modal-title" class="text-lg font-bold text-slate-900">
                                "Upload Programme Metrics & WhatsApp Notes"
                            </h2>
                            <p class="mt-1 text-xs text-slate-600">
                                "Pure Rust deterministic checks run before AI synthesis. Missing scores automatically trigger DATA_GAP safeguards."
                            </p>
                        </div>
                        <button
                            type="button"
                            aria-label="Close upload dialog"
                            disabled=move || is_loading.get()
                            on:click=move |_| on_close.run(())
                            class="cursor-pointer rounded-lg p-1.5 text-slate-500 hover:bg-slate-100 hover:text-slate-900"
                        >
                            <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                                <line x1="18" y1="6" x2="6" y2="18" />
                                <line x1="6" y1="6" x2="18" y2="18" />
                            </svg>
                        </button>
                    </div>

                    <form on:submit=handle_submit class="mt-5 space-y-5">
                        {move || validation_error.get().map(|err| view! {
                            <div
                                role="alert"
                                class="rounded-lg border border-red-200 bg-red-50 p-3 text-xs font-medium text-red-800"
                            >
                                {err}
                            </div>
                        })}

                        <div class="flex flex-wrap items-end justify-between gap-3">
                            <div class="min-w-64 flex-1">
                                <label for="ngo-name-input" class="block text-xs font-semibold text-slate-700">
                                    "NGO / Programme Name"
                                </label>
                                <input
                                    id="ngo-name-input"
                                    type="text"
                                    prop:value=move || ngo_name.get()
                                    on:input=move |ev| ngo_name.set(event_target_value(&ev))
                                    class="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-900 focus:border-blue-600 focus:outline-none focus:ring-2 focus:ring-blue-600/20"
                                    placeholder="e.g., Udaan Literacy Foundation"
                                />
                            </div>
                            <button
                                type="button"
                                on:click=fill_sample
                                class="cursor-pointer rounded-lg border border-blue-200 bg-blue-50 px-3 py-2 text-xs font-semibold text-blue-900 hover:bg-blue-100"
                            >
                                "Prefill Sample Data (Editable)"
                            </button>
                        </div>

                        // CSV Input
                        <div>
                            <div class="flex flex-wrap items-center justify-between gap-2">
                                <label for="csv-textarea" class="text-xs font-semibold text-slate-700">
                                    "1. Programme Tracking CSV"
                                </label>
                                <label class="cursor-pointer rounded-md border border-slate-300 bg-slate-50 px-2.5 py-1 text-xs font-medium text-slate-700 hover:bg-slate-100">
                                    <span>"Choose .csv file"</span>
                                    <input
                                        type="file"
                                        accept=".csv,text/csv"
                                        on:change=handle_csv_file
                                        class="sr-only"
                                    />
                                </label>
                            </div>
                            <p class="mt-1 text-[11px] text-slate-500">
                                "Required headers: "
                                <code class="rounded bg-slate-100 px-1 py-0.5 font-mono text-[10px]">
                                    "center_id,center_name,week,sessions_held,enrolled_students,avg_attendance,baseline_reading_score,endline_reading_score,assessments_completed"
                                </code>
                            </p>
                            <textarea
                                id="csv-textarea"
                                rows="6"
                                prop:value=move || csv_text.get()
                                on:input=move |ev| csv_text.set(event_target_value(&ev))
                                placeholder="Paste CSV rows here or choose a .csv file..."
                                class="mt-2 w-full rounded-lg border border-slate-300 bg-slate-50/50 p-3 font-mono text-xs text-slate-900 focus:border-blue-600 focus:bg-white focus:outline-none focus:ring-2 focus:ring-blue-600/20"
                            ></textarea>
                        </div>

                        // WhatsApp Input
                        <div>
                            <div class="flex flex-wrap items-center justify-between gap-2">
                                <label for="whatsapp-textarea" class="text-xs font-semibold text-slate-700">
                                    "2. Facilitator WhatsApp Export (.txt)"
                                </label>
                                <label class="cursor-pointer rounded-md border border-slate-300 bg-slate-50 px-2.5 py-1 text-xs font-medium text-slate-700 hover:bg-slate-100">
                                    <span>"Choose .txt file"</span>
                                    <input
                                        type="file"
                                        accept=".txt,text/plain"
                                        on:change=handle_txt_file
                                        class="sr-only"
                                    />
                                </label>
                            </div>
                            <p class="mt-1 text-[11px] text-slate-500">
                                "Format: "
                                <code class="rounded bg-slate-100 px-1 py-0.5 font-mono text-[10px]">
                                    "[DD/MM/YY, HH:MM] Facilitator Name: Message"
                                </code>
                            </p>
                            <textarea
                                id="whatsapp-textarea"
                                rows="6"
                                prop:value=move || whatsapp_text.get()
                                on:input=move |ev| whatsapp_text.set(event_target_value(&ev))
                                placeholder="Paste WhatsApp facilitator notes here or choose a .txt file..."
                                class="mt-2 w-full rounded-lg border border-slate-300 bg-slate-50/50 p-3 font-mono text-xs text-slate-900 focus:border-blue-600 focus:bg-white focus:outline-none focus:ring-2 focus:ring-blue-600/20"
                            ></textarea>
                        </div>

                        <div class="flex items-center justify-end gap-3 border-t border-slate-200 pt-4">
                            <button
                                type="button"
                                disabled=move || is_loading.get()
                                on:click=move |_| on_close.run(())
                                class="cursor-pointer rounded-lg border border-slate-300 bg-white px-4 py-2 text-sm font-semibold text-slate-700 hover:bg-slate-50"
                            >
                                "Cancel"
                            </button>
                            <button
                                type="submit"
                                disabled=move || is_loading.get()
                                class="inline-flex cursor-pointer items-center gap-2 rounded-lg bg-blue-800 px-4 py-2 text-sm font-semibold text-white shadow-sm hover:bg-blue-900 disabled:cursor-not-allowed disabled:opacity-60"
                            >
                                {move || if is_loading.get() { "Analyzing..." } else { "Run Impact Analysis" }}
                            </button>
                        </div>
                    </form>
                </div>
            </div>
        </Show>
    }
}

fn read_selected_text_file(
    ev: Event,
    target_signal: RwSignal<String>,
    err_signal: RwSignal<Option<String>>,
) {
    let Some(target) = ev.target() else {
        return;
    };
    let Ok(input) = target.dyn_into::<HtmlInputElement>() else {
        return;
    };
    let Some(files) = input.files() else {
        return;
    };
    let Some(file) = files.item(0) else {
        return;
    };
    let Ok(reader) = FileReader::new() else {
        err_signal.set(Some("Unable to initialize browser FileReader.".into()));
        return;
    };
    let reader_clone = reader.clone();
    let onload = Closure::once_into_js(move |_e: ProgressEvent| {
        if let Ok(result) = reader_clone.result() {
            if let Some(text) = result.as_string() {
                target_signal.set(text);
                err_signal.set(None);
            } else {
                err_signal.set(Some("Uploaded file is not valid UTF-8 text.".into()));
            }
        }
    });
    reader.set_onload(Some(onload.unchecked_ref::<Function>()));
    if reader.read_as_text(&file).is_err() {
        err_signal.set(Some("Failed to read selected file.".into()));
    }
}
