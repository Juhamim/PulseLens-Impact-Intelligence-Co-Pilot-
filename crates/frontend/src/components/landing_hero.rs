use leptos::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PreviewTab {
    Kothrud,
    Baner,
    Wakad,
}

#[component]
pub fn LandingHero(
    is_loading: ReadSignal<bool>,
    on_load_sample: Callback<()>,
    on_open_upload: Callback<()>,
) -> impl IntoView {
    let preview_tab = RwSignal::new(PreviewTab::Kothrud);

    view! {
        <div class="mx-auto max-w-7xl space-y-10 pb-12 pt-4 fade-in">
            // 1. 12-Column Split Hero Banner
            <section class="relative overflow-hidden rounded-3xl border border-slate-200/80 bg-white/90 p-6 shadow-3d-xl backdrop-blur-md sm:p-10 lg:p-12">
                // Soft ambient glows
                <div class="pointer-events-none absolute -left-16 -top-16 h-64 w-64 rounded-full bg-blue-500/15 blur-3xl" aria-hidden="true"></div>
                <div class="pointer-events-none absolute -bottom-20 -right-12 h-72 w-72 rounded-full bg-emerald-500/15 blur-3xl" aria-hidden="true"></div>

                <div class="relative z-10 grid grid-cols-1 items-center gap-10 lg:grid-cols-12">
                    // Left 7 cols: Value Prop & CTAs
                    <div class="lg:col-span-7">
                        <div class="flex flex-wrap items-center gap-2.5">
                            <span class="inline-flex items-center gap-2 rounded-full border border-blue-200 bg-blue-50 px-3 py-1 text-xs font-bold text-blue-900 shadow-2xs">
                                <span class="live-dot" aria-hidden="true"></span>
                                "100% Rust · Cloudflare + Gemini API"
                            </span>
                            <span class="rounded-full border border-slate-200 bg-slate-50 px-3 py-1 text-xs font-semibold text-slate-600">
                                "Built for NGO Programme Managers"
                            </span>
                        </div>

                        <h2 class="mt-5 text-3xl font-bold tracking-tight text-slate-900 sm:text-4xl lg:text-5xl lg:leading-[1.12]">
                            "Turn messy spreadsheets & WhatsApp notes into "
                            <span class="bg-gradient-to-r from-blue-800 via-blue-600 to-indigo-600 bg-clip-text text-transparent">
                                "verified impact decisions."
                            </span>
                        </h2>

                        <p class="mt-4 max-w-2xl text-base leading-relaxed text-slate-600 sm:text-lg">
                            "Spot enrollment-vs-learning divergences, uncover silent attendance drop-offs from verbatim field quotes, and block unverified claims with automatic "
                            <code class="rounded bg-amber-50 px-1.5 py-0.5 font-mono text-sm font-semibold text-amber-900 ring-1 ring-amber-200">
                                "DATA_GAP"
                            </code>
                            " safeguards."
                        </p>

                        // Primary CTAs
                        <div class="mt-7 flex flex-wrap items-center gap-3.5">
                            <button
                                type="button"
                                disabled=move || is_loading.get()
                                on:click=move |_| on_load_sample.run(())
                                class="group inline-flex cursor-pointer items-center gap-2.5 rounded-xl bg-gradient-to-br from-blue-700 to-blue-900 px-6 py-3.5 text-sm font-bold text-white shadow-glow-blue transition-all hover:-translate-y-0.5 hover:from-blue-600 hover:to-blue-800 hover:shadow-glow-blue-lg active:scale-95 disabled:cursor-not-allowed disabled:opacity-60"
                            >
                                <Show
                                    when=move || is_loading.get()
                                    fallback=|| view! {
                                        <svg class="h-4 w-4 transition-transform group-hover:scale-110" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                                            <polygon points="5 3 19 12 5 21 5 3" />
                                        </svg>
                                    }
                                >
                                    <svg class="h-4 w-4 animate-spin" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                                        <circle cx="12" cy="12" r="10" stroke-opacity="0.25" />
                                        <path d="M12 2a10 10 0 0 1 10 10" />
                                    </svg>
                                </Show>
                                <span>"Load Sample NGO Data (1-Click Demo)"</span>
                                <svg class="h-4 w-4 text-blue-200 transition-transform group-hover:translate-x-1" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                                    <path d="M5 12h14" />
                                    <path d="m12 5 7 7-7 7" />
                                </svg>
                            </button>

                            <button
                                type="button"
                                disabled=move || is_loading.get()
                                on:click=move |_| on_open_upload.run(())
                                class="inline-flex cursor-pointer items-center gap-2 rounded-xl border border-slate-300 bg-white px-5 py-3.5 text-sm font-semibold text-slate-800 shadow-xs transition-all hover:-translate-y-0.5 hover:border-blue-400 hover:bg-blue-50/40 active:scale-95 disabled:opacity-60"
                            >
                                <svg class="h-4 w-4 text-blue-800" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true">
                                    <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
                                    <polyline points="17 8 12 3 7 8" />
                                    <line x1="12" y1="3" x2="12" y2="15" />
                                </svg>
                                <span>"Upload Custom CSV & Notes"</span>
                            </button>
                        </div>

                        // Telemetry Trust Strip
                        <div class="mt-7 grid grid-cols-2 gap-3 border-t border-slate-200/70 pt-5 sm:grid-cols-4">
                            <div>
                                <p class="tabular-nums text-lg font-bold text-slate-900">"5 Centres"</p>
                                <p class="text-[11px] font-medium text-slate-500">"8-week Pune demo"</p>
                            </div>
                            <div>
                                <p class="tabular-nums text-lg font-bold text-blue-800">"0% AI Math"</p>
                                <p class="text-[11px] font-medium text-slate-500">"Pure Rust formulas"</p>
                            </div>
                            <div>
                                <p class="tabular-nums text-lg font-bold text-amber-700">"<75% Flag"</p>
                                <p class="text-[11px] font-medium text-slate-500">"Zero-overclaim guard"</p>
                            </div>
                            <div>
                                <p class="tabular-nums text-lg font-bold text-emerald-700">"100% Cited"</p>
                                <p class="text-[11px] font-medium text-slate-500">"Verbatim WhatsApp logs"</p>
                            </div>
                        </div>
                    </div>

                    // Right 5 cols: Interactive Live Signal Preview Card
                    <div class="lg:col-span-5">
                        <div class="rounded-2xl border border-slate-200/90 bg-gradient-to-br from-slate-900 via-slate-900 to-blue-950 p-5 text-white shadow-3d-xl">
                            <div class="flex items-center justify-between gap-2 border-b border-white/10 pb-3">
                                <div class="flex items-center gap-2">
                                    <span class="h-2.5 w-2.5 rounded-full bg-emerald-400"></span>
                                    <span class="text-xs font-bold tracking-wide text-slate-200">
                                        "Interactive Signal Preview"
                                    </span>
                                </div>
                                <span class="rounded-md bg-white/10 px-2 py-0.5 font-mono text-[10px] text-blue-200">
                                    "Udaan Dataset"
                                </span>
                            </div>

                            // Switchable sample center tabs
                            <div class="mt-3 grid grid-cols-3 gap-1.5 rounded-xl bg-white/5 p-1">
                                <button
                                    type="button"
                                    on:click=move |_| preview_tab.set(PreviewTab::Kothrud)
                                    class=move || preview_tab_cls(preview_tab.get() == PreviewTab::Kothrud)
                                >
                                    "Kothrud"
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| preview_tab.set(PreviewTab::Baner)
                                    class=move || preview_tab_cls(preview_tab.get() == PreviewTab::Baner)
                                >
                                    "Baner"
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| preview_tab.set(PreviewTab::Wakad)
                                    class=move || preview_tab_cls(preview_tab.get() == PreviewTab::Wakad)
                                >
                                    "Wakad"
                                </button>
                            </div>

                            // Dynamic preview body
                            {move || match preview_tab.get() {
                                PreviewTab::Kothrud => view! {
                                    <div class="mt-4 space-y-3.5">
                                        <div class="flex items-center justify-between gap-2">
                                            <span class="rounded-full bg-red-500/20 px-2.5 py-0.5 text-[11px] font-bold text-red-300 ring-1 ring-red-400/40">
                                                "CRITICAL_DIVERGENCE"
                                            </span>
                                            <span class="tabular-nums text-xs font-semibold text-slate-300">
                                                "93.6% Data Complete"
                                            </span>
                                        </div>
                                        <p class="text-sm font-semibold text-white">
                                            "Reach jumped +38.3% (32 → 47 kids), while reading scores fell -12.0%."
                                        </p>
                                        // Mini divergence SVG
                                        <div class="rounded-xl bg-white/5 p-3 ring-1 ring-white/10">
                                            <div class="flex justify-between text-[10px] text-slate-400 mb-1">
                                                <span>"W1–W8 Enrollment vs Reading"</span>
                                                <span class="text-red-300 font-mono">"+38.3% / -12.0%"</span>
                                            </div>
                                            <svg viewBox="0 0 240 54" class="h-12 w-full" aria-hidden="true">
                                                <polyline fill="none" stroke="#60A5FA" stroke-width="2.5" stroke-linecap="round" points="10,40 42,40 74,40 106,40 138,24 170,18 202,18 230,12" />
                                                <polyline fill="none" stroke="#F87171" stroke-width="2.5" stroke-linecap="round" points="10,16 42,20 74,24 106,28 138,32 170,38 202,42 230,42" />
                                            </svg>
                                        </div>
                                        <blockquote class="rounded-xl border-l-2 border-blue-400 bg-white/5 p-3 text-xs italic text-slate-200">
                                            "\"44 kids showed up today, only 1 volunteer. Ran out of Level-2 workbooks.\""
                                            <footer class="mt-1 not-italic text-[10px] text-blue-300">
                                                "2026-11-14 · Rohan (Facilitator)"
                                            </footer>
                                        </blockquote>
                                    </div>
                                }.into_any(),
                                PreviewTab::Baner => view! {
                                    <div class="mt-4 space-y-3.5">
                                        <div class="flex items-center justify-between gap-2">
                                            <span class="rounded-full bg-amber-500/20 px-2.5 py-0.5 text-[11px] font-bold text-amber-300 ring-1 ring-amber-400/40">
                                                "DATA_GAP SAFEGUARD"
                                            </span>
                                            <span class="tabular-nums text-xs font-semibold text-amber-200">
                                                "62.5% Scores Missing"
                                            </span>
                                        </div>
                                        <p class="text-sm font-semibold text-white">
                                            "Impact ranking refused: 5 of 8 weeks are NULL and only 12/32 learners tested."
                                        </p>
                                        <div class="rounded-xl bg-white/5 p-3 ring-1 ring-white/10">
                                            <div class="flex justify-between text-[10px] text-slate-400 mb-1.5">
                                                <span>"Assessment Completeness (Min 75%)"</span>
                                                <span class="text-amber-300 font-mono">"37.5%"</span>
                                            </div>
                                            <div class="relative h-2.5 w-full overflow-hidden rounded-full bg-white/10">
                                                <div class="absolute top-0 bottom-0 left-[75%] border-l border-dashed border-white/70"></div>
                                                <div class="h-full w-[37.5%] rounded-full bg-amber-400"></div>
                                            </div>
                                        </div>
                                        <blockquote class="rounded-xl border-l-2 border-amber-400 bg-white/5 p-3 text-xs italic text-slate-200">
                                            "\"Haven't finished testing batch B yet, will send next week.\""
                                            <footer class="mt-1 not-italic text-[10px] text-amber-300">
                                                "2026-11-14 · Sameer (Facilitator)"
                                            </footer>
                                        </blockquote>
                                    </div>
                                }.into_any(),
                                PreviewTab::Wakad => view! {
                                    <div class="mt-4 space-y-3.5">
                                        <div class="flex items-center justify-between gap-2">
                                            <span class="rounded-full bg-emerald-500/20 px-2.5 py-0.5 text-[11px] font-bold text-emerald-300 ring-1 ring-emerald-400/40">
                                                "BRIGHT_SPOT"
                                            </span>
                                            <span class="tabular-nums text-xs font-semibold text-emerald-200">
                                                "95.5% Data Complete"
                                            </span>
                                        </div>
                                        <p class="text-sm font-semibold text-white">
                                            "Smallest cohort (22 learners) delivered +42.0% reading score growth."
                                        </p>
                                        <div class="rounded-xl bg-white/5 p-3 ring-1 ring-white/10">
                                            <div class="flex justify-between text-[10px] text-slate-400 mb-1">
                                                <span>"Baseline 40.0 → Endline 56.8"</span>
                                                <span class="text-emerald-300 font-mono">"+42.0%"</span>
                                            </div>
                                            <svg viewBox="0 0 240 54" class="h-12 w-full" aria-hidden="true">
                                                <polyline fill="none" stroke="#34D399" stroke-width="2.5" stroke-linecap="round" points="10,44 42,38 74,32 106,26 138,20 170,15 202,11 230,8" />
                                            </svg>
                                        </div>
                                        <blockquote class="rounded-xl border-l-2 border-emerald-400 bg-white/5 p-3 text-xs italic text-slate-200">
                                            "\"Tried 15-min peer-reading pairs this month—shy kids are reading aloud now.\""
                                            <footer class="mt-1 not-italic text-[10px] text-emerald-300">
                                                "2026-10-24 · Meera (Facilitator)"
                                            </footer>
                                        </blockquote>
                                    </div>
                                }.into_any(),
                            }}

                            <button
                                type="button"
                                disabled=move || is_loading.get()
                                on:click=move |_| on_load_sample.run(())
                                class="mt-4 flex w-full cursor-pointer items-center justify-center gap-2 rounded-xl bg-white/10 py-2.5 text-xs font-bold text-blue-200 transition hover:bg-white/20 hover:text-white disabled:opacity-50"
                            >
                                <span>"Run Full 5-Centre Analysis & Visuals →"</span>
                            </button>
                        </div>
                    </div>
                </div>
            </section>

            // 2. Built-in Udaan Scenario Strip (5 Centres at a Glance)
            <section aria-label="Built-in Udaan Literacy Foundation Scenarios" class="space-y-4">
                <div class="flex flex-wrap items-end justify-between gap-2 px-1">
                    <div>
                        <p class="text-xs font-bold uppercase tracking-wider text-blue-800">
                            "Included Synthetic Benchmark Dataset"
                        </p>
                        <h3 class="text-xl font-bold text-slate-900">
                            "Udaan Literacy Foundation · 5 Pune Centres × 8 Weeks"
                        </h3>
                    </div>
                    <button
                        type="button"
                        disabled=move || is_loading.get()
                        on:click=move |_| on_load_sample.run(())
                        class="cursor-pointer text-xs font-bold text-blue-800 hover:underline disabled:opacity-50"
                    >
                        "Launch interactive dashboard →"
                    </button>
                </div>

                <div class="grid grid-cols-1 gap-3.5 sm:grid-cols-2 lg:grid-cols-5">
                    <ScenarioPill
                        center="Kothrud"
                        pattern="Divergence Alert"
                        metric="Reach +38.3% · Score -12.0%"
                        tone="red"
                        on_click=on_load_sample
                    />
                    <ScenarioPill
                        center="Hadapsar"
                        pattern="Silent Drop-Off"
                        metric="Sessions 16/16 · Att -41.4%"
                        tone="amber"
                        on_click=on_load_sample
                    />
                    <ScenarioPill
                        center="Baner"
                        pattern="Data Gap Trap"
                        metric="62.5% Endline NULL (Blocked)"
                        tone="amber"
                        on_click=on_load_sample
                    />
                    <ScenarioPill
                        center="Wakad"
                        pattern="Bright Spot"
                        metric="22 Kids · Score +42.0%"
                        tone="emerald"
                        on_click=on_load_sample
                    />
                    <ScenarioPill
                        center="Shivajinagar"
                        pattern="Healthy Baseline"
                        metric="Att 86.0% · Score +18.0%"
                        tone="blue"
                        on_click=on_load_sample
                    />
                </div>
            </section>

            // 3. Three Core Architectural Guardrail Cards
            <section aria-label="Core Guardrails" class="grid grid-cols-1 gap-5 md:grid-cols-3">
                <PrincipleCard
                    number="01"
                    title="Deterministic Rust Math"
                    desc="Every attendance rate, enrollment delta, and completeness ratio is computed purely in Rust. The LLM never calculates numbers."
                    color="blue"
                    icon=view! {
                        <svg class="h-6 w-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                            <path d="M12 2L2 7l10 5 10-5-10-5z" />
                            <path d="M2 17l10 5 10-5" />
                            <path d="M2 12l10 5 10-5" />
                        </svg>
                    }
                />
                <PrincipleCard
                    number="02"
                    title="Zero Overclaiming Guard"
                    desc="Any centre under 75% endline completeness or 10 learners triggers DATA_GAP and is excluded from ranking and Q&A claims."
                    color="amber"
                    icon=view! {
                        <svg class="h-6 w-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                            <path d="M10.29 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z" />
                            <line x1="12" y1="9" x2="12" y2="13" />
                            <line x1="12" y1="17" x2="12.01" y2="17" />
                        </svg>
                    }
                />
                <PrincipleCard
                    number="03"
                    title="Verbatim Field Citations"
                    desc="Post-LLM verification ensures every cited quote matches the uploaded WhatsApp log verbatim with exact date and sender."
                    color="emerald"
                    icon=view! {
                        <svg class="h-6 w-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                            <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" />
                        </svg>
                    }
                />
            </section>
        </div>
    }
}

#[component]
fn ScenarioPill(
    center: &'static str,
    pattern: &'static str,
    metric: &'static str,
    tone: &'static str,
    on_click: Callback<()>,
) -> impl IntoView {
    let (border_cls, badge_cls) = match tone {
        "red" => ("border-l-4 border-l-red-600 border-slate-200", "bg-red-50 text-red-800"),
        "amber" => ("border-l-4 border-l-amber-500 border-slate-200", "bg-amber-50 text-amber-900"),
        "emerald" => ("border-l-4 border-l-emerald-600 border-slate-200", "bg-emerald-50 text-emerald-800"),
        _ => ("border-l-4 border-l-blue-700 border-slate-200", "bg-blue-50 text-blue-800"),
    };

    view! {
        <button
            type="button"
            on:click=move |_| on_click.run(())
            class=format!("cursor-pointer rounded-2xl border bg-white/90 p-4 text-left shadow-xs transition hover:-translate-y-0.5 hover:shadow-md {border_cls}")
        >
            <div class="flex items-center justify-between gap-2">
                <span class="text-sm font-bold text-slate-900">{center}</span>
                <span class=format!("rounded-md px-2 py-0.5 text-[10px] font-bold {badge_cls}")>
                    {pattern}
                </span>
            </div>
            <p class="tabular-nums mt-2 text-xs font-semibold text-slate-600">{metric}</p>
        </button>
    }
}

#[component]
fn PrincipleCard(
    number: &'static str,
    title: &'static str,
    desc: &'static str,
    color: &'static str,
    icon: impl IntoView,
) -> impl IntoView {
    let (border, shadow_cls, icon_cls, text_cls) = match color {
        "blue" => (
            "border-blue-200/70 bg-gradient-to-br from-white to-blue-50/70",
            "shadow-glow-blue",
            "text-blue-700",
            "text-blue-950",
        ),
        "amber" => (
            "border-amber-200/70 bg-gradient-to-br from-white to-amber-50/70",
            "shadow-glow-amber",
            "text-amber-700",
            "text-amber-950",
        ),
        "emerald" => (
            "border-emerald-200/70 bg-gradient-to-br from-white to-emerald-50/70",
            "shadow-glow-emerald",
            "text-emerald-700",
            "text-emerald-950",
        ),
        _ => (
            "border-slate-200 bg-white",
            "shadow-sm",
            "text-slate-600",
            "text-slate-900",
        ),
    };

    view! {
        <div class=format!("relative overflow-hidden rounded-2xl border p-6 glass-panel card-3d {border} {shadow_cls}")>
            <div class=format!("absolute right-4 top-4 opacity-20 {icon_cls}") aria-hidden="true">
                {icon}
            </div>
            <div class="relative z-10 flex flex-col gap-3">
                <div class="flex items-center gap-3">
                    <span class=format!("inline-flex h-8 w-8 items-center justify-center rounded-xl border border-white bg-white/80 font-mono text-sm font-bold shadow-2xs {text_cls}")>
                        {number}
                    </span>
                    <h3 class=format!("text-base font-bold tracking-tight {text_cls}")>{title}</h3>
                </div>
                <p class="text-sm leading-relaxed text-slate-600">{desc}</p>
            </div>
        </div>
    }
}

fn preview_tab_cls(active: bool) -> &'static str {
    if active {
        "cursor-pointer rounded-lg bg-blue-600 px-2.5 py-1.5 text-xs font-bold text-white shadow-xs transition"
    } else {
        "cursor-pointer rounded-lg px-2.5 py-1.5 text-xs font-semibold text-slate-300 transition hover:bg-white/10 hover:text-white"
    }
}
