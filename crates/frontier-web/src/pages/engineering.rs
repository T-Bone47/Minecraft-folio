use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelLampTone, VoxelPanel, VoxelPanelMaterial,
};
use frontier_core::ml::{DatasetId, ModelId, run_experiment};
use frontier_core::pipeline::{
    FaultId, PIPELINE_STAGES, RepairId, incident_meta, repair_description, run_pipeline,
};
use frontier_core::xray::{
    build_execution_graph, create_bundled_motorsport_trace, historical_incidents,
    run_aiml_experiment, run_motorsport_experiment, run_systems_experiment,
};
use leptos::prelude::*;

const ENGINEERING_DOCS: [(&str, &str); 8] = [
    (
        "GAMEPLAY_ARCHITECTURE",
        include_str!("../../../../docs/GAMEPLAY_ARCHITECTURE.md"),
    ),
    (
        "PLAYER_AND_CAMERA_SYSTEM",
        include_str!("../../../../docs/PLAYER_AND_CAMERA_SYSTEM.md"),
    ),
    (
        "VEHICLE_SIMULATION",
        include_str!("../../../../docs/VEHICLE_SIMULATION.md"),
    ),
    (
        "TELEMETRY_SCHEMA",
        include_str!("../../../../docs/TELEMETRY_SCHEMA.md"),
    ),
    (
        "MISSION_FRAMEWORK",
        include_str!("../../../../docs/MISSION_FRAMEWORK.md"),
    ),
    (
        "ML_PLAYGROUND",
        include_str!("../../../../docs/ML_PLAYGROUND.md"),
    ),
    (
        "PIPELINE_SIMULATION",
        include_str!("../../../../docs/PIPELINE_SIMULATION.md"),
    ),
    (
        "PROJECT_EVIDENCE",
        include_str!("../../../../docs/PROJECT_EVIDENCE.md"),
    ),
];

#[component]
pub fn EngineeringPage() -> impl IntoView {
    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="MANUAL: 8 DOCS"
                location="ENGINEERING FIELD MANUAL"
                badge_text="X-RAY / LAB"
                badge_label="HISTORY"
                badge_href="/engineering/xray"
            />
            <main id="main-content" class="flex-1 w-full max-w-5xl mx-auto px-4 sm:px-6 py-8 space-y-8 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Amber>"ENGINEERING FIELD MANUAL"</VoxelBadge>
                        <VoxelBadge tone=VoxelBadgeTone::Cyan>"8 EMBEDDED DOCS (COMPILE-TIME)"</VoxelBadge>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">
                        "ENGINEERING FIELD MANUAL"
                    </h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300 leading-relaxed">
                        "Actual methods, telemetry schemas, and implementation boundaries compiled directly from docs/*.md via include_str!. Local demonstrations remain strictly separated from repository-reported results."
                    </p>
                    <nav class="flex flex-wrap gap-2">
                        <a href="/engineering/xray" class="voxel-btn voxel-btn-emerald px-3 py-1.5 text-[10px] font-pixel">"X-RAY DAG"</a>
                        <a href="/engineering/lab" class="voxel-btn voxel-btn-cyan px-3 py-1.5 text-[10px] font-pixel">"PUSH-TO-PROVE LAB"</a>
                        <a href="/engineering/history" class="voxel-btn voxel-btn-gold px-3 py-1.5 text-[10px] font-pixel">"HISTORICAL INCIDENTS"</a>
                    </nav>
                </header>

                <nav aria-label="Embedded documentation sections" class="flex flex-wrap gap-2 font-mono text-xs">
                    {ENGINEERING_DOCS
                        .iter()
                        .map(|(id, _)| view! {
                            <a href=format!("#{id}") class="px-2.5 py-1 border border-[#3f4756] bg-[#121418] text-cyan-300 hover:border-amber-400">
                                {id.replace('_', " ")}
                            </a>
                        })
                        .collect_view()}
                </nav>

                {ENGINEERING_DOCS
                    .iter()
                    .map(|(id, content)| view! {
                        <section id=*id class="scroll-mt-20">
                            <VoxelPanel material=VoxelPanelMaterial::Carbon title=*id title_lamp=VoxelLampTone::Cyan>
                                <div class="space-y-2 min-w-0">
                                    <h2 class="font-pixel text-xs text-amber-300 uppercase">{*id}</h2>
                                    <pre class="bg-[#0b0d12] border border-[#2d333d] p-4 font-mono text-[11px] leading-relaxed text-zinc-200 overflow-x-auto max-w-full whitespace-pre-wrap break-words">
                                        {*content}
                                    </pre>
                                </div>
                            </VoxelPanel>
                        </section>
                    })
                    .collect_view()}
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn EngineeringXRayPage() -> impl IntoView {
    let trace = create_bundled_motorsport_trace();
    let graph = build_execution_graph(&trace);
    let trace_for_inspector = trace.clone();
    let graph_for_inspector = graph.clone();
    let selected_id = RwSignal::new(
        graph
            .nodes
            .first()
            .map(|n| n.id.clone())
            .unwrap_or_default(),
    );
    let view_mode = RwSignal::new(String::from("graph"));
    let total_dur = trace.total_duration_ms.max(0.1);
    let start_base = trace
        .spans
        .first()
        .map(|s| s.start_time_ms)
        .unwrap_or(100.0);

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar status="X-RAY: READY" location="CAUSAL EXECUTION DAG" badge_text="9 SPANS" badge_label="LAB" badge_href="/engineering/lab" />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Emerald>{trace.provenance.replace('_', " ")}</VoxelBadge>
                        <a href="/engineering" class="font-mono text-xs text-zinc-400 hover:text-cyan-300 self-center">"<- Field Manual"</a>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">"FRONTIER X-RAY // CAUSAL DAG"</h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300">{trace.description}</p>
                    <div class="flex flex-wrap gap-2">
                        <button
                            type="button"
                            on:click=move |_| { let _ = view_mode.try_set(String::from("graph")); }
                            class=move || if view_mode.get() == "graph" { "voxel-btn voxel-btn-emerald px-3 py-1.5 text-[10px] font-pixel" } else { "voxel-btn px-3 py-1.5 text-[10px] font-pixel" }
                        >"CAUSAL GRAPH SVG"</button>
                        <button
                            type="button"
                            on:click=move |_| { let _ = view_mode.try_set(String::from("timeline")); }
                            class=move || if view_mode.get() == "timeline" { "voxel-btn voxel-btn-cyan px-3 py-1.5 text-[10px] font-pixel" } else { "voxel-btn px-3 py-1.5 text-[10px] font-pixel" }
                        >"TIMELINE WATERFALL"</button>
                    </div>
                </header>

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 min-w-0">
                    <VoxelPanel material=VoxelPanelMaterial::Carbon title="EXECUTION TRACE" title_lamp=VoxelLampTone::Emerald class="lg:col-span-8 min-w-0">
                        {move || {
                            let mode = view_mode.get();
                            let sel = selected_id.get();
                            if mode == "timeline" {
                                view! {
                                    <div class="space-y-2 font-mono text-xs">
                                        <h2 class="font-pixel text-[10px] text-cyan-300 uppercase">"Span Duration Waterfall"</h2>
                                        {trace.spans.iter().map(|sp| {
                                            let left_pct = ((sp.start_time_ms - start_base) / total_dur * 100.0).clamp(0.0, 96.0);
                                            let width_pct = (sp.duration_ms / total_dur * 100.0).clamp(2.0, 100.0);
                                            let id = sp.span_id.clone();
                                            let is_sel = sp.span_id == sel;
                                            view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| { let _ = selected_id.try_set(id.clone()); }
                                                    class=if is_sel { "w-full text-left p-2 border border-emerald-400 bg-emerald-950/20 space-y-1" } else { "w-full text-left p-2 border border-[#2d333d] bg-[#121418] space-y-1" }
                                                >
                                                    <div class="flex justify-between gap-2 text-[10px]">
                                                        <span class="text-white truncate">{sp.name.clone()}</span>
                                                        <span class="text-cyan-300 shrink-0">{format!("{:.2} ms", sp.duration_ms)}</span>
                                                    </div>
                                                    <div class="relative w-full h-2 bg-[#1c212b]">
                                                        <div class="absolute top-0 h-2 bg-emerald-400" style=format!("left:{left_pct:.1}%;width:{width_pct:.1}%")></div>
                                                    </div>
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            } else {
                                let svg_h = (graph.nodes.len() * 54 + 28).max(200);
                                view! {
                                    <div class="space-y-3 min-w-0">
                                        <h2 class="font-pixel text-[10px] text-emerald-300 uppercase">"Causal Span DAG (Click Any Stage)"</h2>
                                        <div class="bg-[#0e1015] border border-[#2d333d] p-2">
                                            <svg viewBox=format!("0 0 620 {svg_h}") class="w-full h-auto max-w-full block" role="img" aria-label="Causal execution DAG">
                                                {graph.nodes.iter().enumerate().map(|(i, node)| {
                                                    let y = 18 + i * 54;
                                                    let id = node.id.clone();
                                                    let is_sel = node.id == sel;
                                                    let fill = if is_sel { "#0d2e20" } else { "#171c26" };
                                                    let stroke = if is_sel { "#34d399" } else { "#475569" };
                                                    let next_line = (i + 1 < graph.nodes.len()).then(|| {
                                                        let y1 = y + 36;
                                                        let y2 = y + 54;
                                                        view! { <line x1="310" y1=y1 x2="310" y2=y2 stroke="#22d3ee" stroke-width="2" /> }
                                                    });
                                                    view! {
                                                        <g on:click=move |_| { let _ = selected_id.try_set(id.clone()); } class="cursor-pointer">
                                                            <rect x="60" y=y width="500" height="36" fill=fill stroke=stroke stroke-width="2" />
                                                            <text x="76" y={y + 22} fill="#f4f4f5" font-size="11" font-family="monospace">{format!("{}. {}", i + 1, node.name)}</text>
                                                            <text x="544" y={y + 22} text-anchor="end" fill="#22d3ee" font-size="10" font-family="monospace">{format!("{:.2} ms", node.span.duration_ms)}</text>
                                                            {next_line}
                                                        </g>
                                                    }
                                                }).collect_view()}
                                            </svg>
                                        </div>
                                    </div>
                                }.into_any()
                            }
                        }}
                    </VoxelPanel>

                    <VoxelPanel material=VoxelPanelMaterial::Deepslate title="SPAN INSPECTOR" title_lamp=VoxelLampTone::Cyan class="lg:col-span-4 min-w-0">
                        {move || {
                            let sel = selected_id.get();
                            let span = graph_for_inspector
                                .nodes
                                .iter()
                                .find(|n| n.id == sel)
                                .map(|n| &n.span)
                                .or_else(|| trace_for_inspector.spans.first());
                            span.map(|sp| view! {
                                <div class="space-y-3 font-mono text-xs">
                                    <h2 class="font-pixel text-[10px] text-white uppercase">{sp.name.clone()}</h2>
                                    <div class="text-cyan-300 text-[11px]">{format!("{} :: {}", sp.source_ref.file, sp.source_ref.symbol)}</div>
                                    <div class="space-y-1">
                                        <div class="text-[10px] text-zinc-400">"INPUT SUMMARY"</div>
                                        <pre class="bg-[#0b0d12] border border-[#2d333d] p-2 text-[10px] text-amber-200 overflow-x-auto max-w-full whitespace-pre-wrap break-words">{serde_json::to_string_pretty(&sp.input_summary).unwrap_or_default()}</pre>
                                    </div>
                                    <div class="space-y-1">
                                        <div class="text-[10px] text-zinc-400">"OUTPUT SUMMARY"</div>
                                        <pre class="bg-[#0b0d12] border border-[#2d333d] p-2 text-[10px] text-emerald-200 overflow-x-auto max-w-full whitespace-pre-wrap break-words">{serde_json::to_string_pretty(&sp.output_summary).unwrap_or_default()}</pre>
                                    </div>
                                </div>
                            })
                        }}
                    </VoxelPanel>
                </div>
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn EngineeringLabPage() -> impl IntoView {
    let speed_mult = RwSignal::new(1.0_f64);
    let leak_toggle = RwSignal::new(false);
    let fault_choice = RwSignal::new(String::from("DUPLICATE_PACKET"));
    let auto_repair = RwSignal::new(true);

    let ml_dataset = RwSignal::new(DatasetId::Classification);
    let ml_model = RwSignal::new(ModelId::Linear);
    let pipe_fault = RwSignal::new(FaultId::Duplicates);
    let pipe_repair = RwSignal::new(RepairId::Deduplicate);

    let moto_out = Memo::new(move |_| run_motorsport_experiment(speed_mult.get()));
    let aiml_out = Memo::new(move |_| run_aiml_experiment(leak_toggle.get(), 0.8));
    let sys_out =
        Memo::new(move |_| run_systems_experiment(&fault_choice.get(), auto_repair.get()));
    let ml_exp = Memo::new(move |_| run_experiment(ml_dataset.get(), ml_model.get(), 200, 0.01));
    let pipe_res = Memo::new(move |_| run_pipeline(pipe_fault.get(), pipe_repair.get()));

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar status="LAB: DETERMINISTIC" location="PUSH-TO-PROVE LAB" badge_text="ML + PIPELINE" badge_label="X-RAY" badge_href="/engineering/xray" />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Emerald>"PUSH-TO-PROVE LAB"</VoxelBadge>
                        <a href="/engineering" class="font-mono text-xs text-zinc-400 hover:text-cyan-300 self-center">"<- Field Manual"</a>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">"LIVE ALGORITHM VERIFICATION LAB"</h1>
                </header>

                <div class="grid grid-cols-1 lg:grid-cols-3 gap-5 min-w-0">
                    <VoxelPanel material=VoxelPanelMaterial::Carbon title="1. TELEMETRY DELTA" title_lamp=VoxelLampTone::Cyan>
                        <div class="space-y-3 font-mono text-xs">
                            <h2 class="font-pixel text-[10px] text-cyan-300 uppercase">"Lap Speed Multiplier"</h2>
                            <input type="range" min="0.85" max="1.15" step="0.01" class="w-full accent-cyan-400"
                                prop:value=move || speed_mult.get().to_string()
                                on:input=move |ev| {
                                    if let Ok(v) = event_target_value(&ev).parse::<f64>() { let _ = speed_mult.try_set(v); }
                                }
                            />
                            {move || {
                                let o = moto_out.get();
                                view! {
                                    <div class="space-y-1 text-[11px]">
                                        <div class="text-white">{format!("Multiplier: {:.2}x · Verdict: {}", speed_mult.get(), o.verdict)}</div>
                                        <div class="text-emerald-300">{format!("Delta: {:+.3}s ({} aligned slices)", o.total_delta_seconds, o.aligned_sample_count)}</div>
                                    </div>
                                }
                            }}
                        </div>
                    </VoxelPanel>

                    <VoxelPanel material=VoxelPanelMaterial::Carbon title="2. ML LEAKAGE GUARD" title_lamp=VoxelLampTone::Amber>
                        <div class="space-y-3 font-mono text-xs">
                            <h2 class="font-pixel text-[10px] text-amber-300 uppercase">"Leakage Injection"</h2>
                            <label class="flex items-center gap-2 cursor-pointer">
                                <input type="checkbox" class="accent-amber-400"
                                    prop:checked=move || leak_toggle.get()
                                    on:change=move |ev| { let _ = leak_toggle.try_set(event_target_checked(&ev)); }
                                />
                                <span>"Include target leakage feature"</span>
                            </label>
                            {move || {
                                let o = aiml_out.get();
                                view! {
                                    <div class="space-y-1 text-[11px]">
                                        <div class=if o.leakage_detected { "text-red-300 font-bold" } else { "text-emerald-300 font-bold" }>{o.verdict}</div>
                                        <div class="text-zinc-300">{format!("Train R2: {:.3} · Test R2: {:.3} · RMSE: {:.4}", o.train_r2, o.test_r2, o.test_rmse)}</div>
                                    </div>
                                }
                            }}
                        </div>
                    </VoxelPanel>

                    <VoxelPanel material=VoxelPanelMaterial::Carbon title="3. SYSTEMS INVARIANTS" title_lamp=VoxelLampTone::Emerald>
                        <div class="space-y-3 font-mono text-xs">
                            <h2 class="font-pixel text-[10px] text-emerald-300 uppercase">"Fault & Repair"</h2>
                            <select class="w-full bg-[#0b0d12] border border-[#3f4756] p-1.5 text-zinc-100"
                                prop:value=move || fault_choice.get()
                                on:change=move |ev| { let _ = fault_choice.try_set(event_target_value(&ev)); }
                            >
                                <option value="DUPLICATE_PACKET">"Duplicate Packet"</option>
                                <option value="OUT_OF_ORDER_TIMESTAMP">"Out-of-Order Timestamp"</option>
                                <option value="SCHEMA_CORRUPTION">"Schema Corruption"</option>
                                <option value="CLOCK_DRIFT">"Clock Drift"</option>
                            </select>
                            <label class="flex items-center gap-2 cursor-pointer">
                                <input type="checkbox" class="accent-emerald-400"
                                    prop:checked=move || auto_repair.get()
                                    on:change=move |ev| { let _ = auto_repair.try_set(event_target_checked(&ev)); }
                                />
                                <span>"Enable auto-repair stage"</span>
                            </label>
                            {move || {
                                let o = sys_out.get();
                                view! {
                                    <div class="space-y-1 text-[11px]">
                                        <div class=if o.invariants_satisfied { "text-emerald-300 font-bold" } else { "text-red-300 font-bold" }>{o.verdict}</div>
                                        <div class="text-zinc-300">{format!("{} / {} packets passed · {} faults detected", o.packets_passed, o.packets_received, o.detected_faults.len())}</div>
                                    </div>
                                }
                            }}
                        </div>
                    </VoxelPanel>
                </div>

                <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 min-w-0">
                    <VoxelPanel material=VoxelPanelMaterial::Deepslate title="IN-BROWSER ML TRAINER (frontier_core::ml)" title_lamp=VoxelLampTone::Cyan>
                        <div class="space-y-3 font-mono text-xs">
                            <h2 class="font-pixel text-[10px] text-white uppercase">"Train vs Baseline"</h2>
                            <div class="grid grid-cols-2 gap-2">
                                <select class="bg-[#0b0d12] border border-[#3f4756] p-1.5 text-zinc-100"
                                    on:change=move |ev| {
                                        let ds = match event_target_value(&ev).as_str() {
                                            "regression" => DatasetId::Regression,
                                            "forecast" => DatasetId::Forecast,
                                            _ => DatasetId::Classification,
                                        };
                                        let _ = ml_dataset.try_set(ds);
                                        if ds != DatasetId::Classification { let _ = ml_model.try_set(ModelId::Linear); }
                                    }
                                >
                                    <option value="classification">"Classification (Alerts)"</option>
                                    <option value="regression">"Regression (Lap Time)"</option>
                                    <option value="forecast">"Forecast (Demand)"</option>
                                </select>
                                <select
                                    class="bg-[#0b0d12] border border-[#3f4756] p-1.5 text-zinc-100"
                                    prop:value=move || match ml_model.get() {
                                        ModelId::Stump => "stump",
                                        ModelId::Linear => "linear",
                                    }
                                    on:change=move |ev| {
                                        let m = if event_target_value(&ev) == "stump" { ModelId::Stump } else { ModelId::Linear };
                                        let _ = ml_model.try_set(m);
                                    }
                                >
                                    <option value="linear">"Linear / Logistic"</option>
                                    <option value="stump">"Decision Stump (Class. only)"</option>
                                </select>
                            </div>
                            {move || match ml_exp.get() {
                                Ok(res) => view! {
                                    <div class="space-y-2 text-[11px]">
                                        <div class="text-cyan-300">{format!("{} · train={} test={}", res.dataset.name, res.train_ids.len(), res.test_ids.len())}</div>
                                        <div class="text-emerald-300">
                                            {res.metrics.iter().map(|(k, v)| format!("{k}: {v:.3}")).collect::<Vec<_>>().join(" | ")}
                                        </div>
                                        <div class="text-zinc-400">{format!("Baseline: {}", res.baseline_name)}</div>
                                    </div>
                                }.into_any(),
                                Err(e) => view! { <div class="text-amber-300">{e}</div> }.into_any(),
                            }}
                        </div>
                    </VoxelPanel>

                    <VoxelPanel material=VoxelPanelMaterial::Deepslate title="10-STAGE PIPELINE SIM (frontier_core::pipeline)" title_lamp=VoxelLampTone::Amber>
                        <div class="space-y-3 font-mono text-xs">
                            <h2 class="font-pixel text-[10px] text-white uppercase">{move || incident_meta(pipe_fault.get()).title}</h2>
                            <div class="grid grid-cols-2 gap-2">
                                <select class="bg-[#0b0d12] border border-[#3f4756] p-1.5 text-zinc-100"
                                    on:change=move |ev| {
                                        let f = match event_target_value(&ev).as_str() {
                                            "malformed" => FaultId::Malformed,
                                            "out-of-order" => FaultId::OutOfOrder,
                                            "delayed" => FaultId::Delayed,
                                            "backlog" => FaultId::Backlog,
                                            "schema" => FaultId::Schema,
                                            "missing" => FaultId::Missing,
                                            _ => FaultId::Duplicates,
                                        };
                                        let _ = pipe_fault.try_set(f);
                                    }
                                >
                                    <option value="duplicates">"Duplicates"</option>
                                    <option value="malformed">"Malformed JSON"</option>
                                    <option value="out-of-order">"Out of Order"</option>
                                    <option value="delayed">"Delayed"</option>
                                    <option value="backlog">"Backlog"</option>
                                    <option value="schema">"Schema v2"</option>
                                    <option value="missing">"Missing Channel"</option>
                                </select>
                                <select class="bg-[#0b0d12] border border-[#3f4756] p-1.5 text-zinc-100"
                                    on:change=move |ev| {
                                        let r = match event_target_value(&ev).as_str() {
                                            "none" => RepairId::None,
                                            "quarantine" => RepairId::Quarantine,
                                            "reorder" => RepairId::Reorder,
                                            "wait" => RepairId::Wait,
                                            "scale" => RepairId::Scale,
                                            "adapter" => RepairId::Adapter,
                                            _ => RepairId::Deduplicate,
                                        };
                                        let _ = pipe_repair.try_set(r);
                                    }
                                >
                                    <option value="deduplicate">"Deduplicate"</option>
                                    <option value="none">"No repair"</option>
                                    <option value="quarantine">"Quarantine"</option>
                                    <option value="reorder">"Reorder"</option>
                                    <option value="wait">"Extend Deadline"</option>
                                    <option value="scale">"Scale Capacity"</option>
                                    <option value="adapter">"Schema Adapter"</option>
                                </select>
                            </div>
                            {move || {
                                let res = pipe_res.get();
                                view! {
                                    <div class="space-y-2 text-[11px]">
                                        <div class=if res.recovered { "text-emerald-300 font-bold" } else { "text-red-300 font-bold" }>
                                            {format!("{} · processed={} rejected={} backlog={} ({})", if res.recovered { "INVARIANT PASS" } else { "INVARIANT FAIL" }, res.processed, res.rejected, res.backlog, repair_description(pipe_repair.get()))}
                                        </div>
                                        <div class="text-zinc-400">{format!("Stages: {}", PIPELINE_STAGES.iter().zip(res.stage_counts.iter()).map(|(st, n)| format!("{st}:{n}")).collect::<Vec<_>>().join(" -> "))}</div>
                                    </div>
                                }
                            }}
                        </div>
                    </VoxelPanel>
                </div>
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn EngineeringHistoryPage() -> impl IntoView {
    let incidents = historical_incidents();
    let selected_id = RwSignal::new(incidents.first().map(|i| i.id.clone()).unwrap_or_default());

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar status="TIME MACHINE" location="HISTORICAL INCIDENTS" badge_text="3 COMMITS" badge_label="X-RAY" badge_href="/engineering/xray" />
            <main id="main-content" class="flex-1 w-full max-w-6xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Cyan>"ENGINEERING TIME MACHINE"</VoxelBadge>
                        <a href="/engineering" class="font-mono text-xs text-zinc-400 hover:text-cyan-300 self-center">"<- Field Manual"</a>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">"VERIFIED HISTORICAL INCIDENTS"</h1>
                </header>

                <div class="flex flex-wrap gap-2">
                    {incidents
                        .iter()
                        .map(|inc| {
                            let id = inc.id.clone();
                            let id_cmp = inc.id.clone();
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| { let _ = selected_id.try_set(id.clone()); }
                                    class=move || if selected_id.get() == id_cmp {
                                        "voxel-btn voxel-btn-cyan px-3 py-1.5 text-[10px] font-pixel"
                                    } else {
                                        "voxel-btn px-3 py-1.5 text-[10px] font-pixel"
                                    }
                                >
                                    {inc.id.clone()}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>

                {move || {
                    let sel = selected_id.get();
                    let inc = incidents.iter().find(|i| i.id == sel).or_else(|| incidents.first());
                    inc.map(|i| {
                        let title = i.extra.get("title").and_then(serde_json::Value::as_str).unwrap_or(&i.id).to_string();
                        let symptom = i.extra.get("symptom").and_then(serde_json::Value::as_str).unwrap_or("").to_string();
                        let b_sha: String = i.before_commit.chars().take(10).collect();
                        let a_sha: String = i.after_commit.chars().take(10).collect();
                        view! {
                            <VoxelPanel material=VoxelPanelMaterial::Carbon title=title.clone() title_lamp=VoxelLampTone::Cyan>
                                <div class="space-y-4 font-mono text-xs min-w-0">
                                    <h2 class="font-pixel text-xs text-white uppercase">{title}</h2>
                                    <div class="flex flex-wrap gap-2 text-[10px]">
                                        <span class="border border-red-500/40 bg-red-950/20 px-2 py-0.5 text-red-300">{format!("before: {b_sha}")}</span>
                                        <span class="border border-emerald-500/40 bg-emerald-950/20 px-2 py-0.5 text-emerald-300">{format!("after: {a_sha}")}</span>
                                        <span class="border border-cyan-500/40 bg-cyan-950/20 px-2 py-0.5 text-cyan-300">{format!("verify: {}", i.verification_test)}</span>
                                    </div>
                                    <p class="text-zinc-300">{format!("Symptom: {symptom}")}</p>
                                    <p class="text-amber-200">{format!("Root cause: {}", i.root_cause)}</p>
                                    <div class="grid grid-cols-1 lg:grid-cols-2 gap-3 min-w-0">
                                        <div class="space-y-1 min-w-0">
                                            <div class="text-[10px] text-red-300">"BEFORE"</div>
                                            <pre class="bg-[#0b0d12] border border-red-500/30 p-3 text-[11px] text-zinc-200 overflow-x-auto max-w-full whitespace-pre-wrap break-words">{i.before_snippet.clone()}</pre>
                                        </div>
                                        <div class="space-y-1 min-w-0">
                                            <div class="text-[10px] text-emerald-300">"AFTER"</div>
                                            <pre class="bg-[#0b0d12] border border-emerald-500/30 p-3 text-[11px] text-zinc-200 overflow-x-auto max-w-full whitespace-pre-wrap break-words">{i.after_snippet.clone()}</pre>
                                        </div>
                                    </div>
                                </div>
                            </VoxelPanel>
                        }
                    })
                }}
            </main>
            <PortfolioFooter />
        </div>
    }
}
