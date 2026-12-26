use crate::components::world::bridge::WorldUiState;
use crate::components::world::modal_frame::WorldModalFrame;
use frontier_core::frontier_director::{
    get_all_experiences, get_evidence_record, get_experience_by_id,
};
use leptos::prelude::*;
use serde_json::Value;

pub const LAYER_TABS: &[(&str, &str, &str)] = &[
    ("problem", "1. Problem & Invariants", "1"),
    ("architecture", "2. Architecture & Flow", "2"),
    ("algorithm", "3. Algorithm & Code", "3"),
    ("evidence", "4. Test Proofs & Benchmarks", "4"),
    ("tradeoffs", "5. Trade-offs & Alternatives", "5"),
    ("source", "6. Verified Source Files", "6"),
];

fn s(v: Option<&Value>, key: &str) -> String {
    v.and_then(|x| x.get(key))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn slist(v: Option<&Value>, key: &str) -> Vec<String> {
    v.and_then(|x| x.get(key))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

#[component]
pub fn EngineeringProofInspector(ui: WorldUiState) -> impl IntoView {
    let experiences = get_all_experiences();

    view! {
        <Show when=move || ui.inspector_open.get()>
            <WorldModalFrame
                aria_label="Engineering Proof Inspector"
                overlay_class="fixed inset-0 z-[120] flex items-center justify-center bg-black/85 backdrop-blur-md p-2 sm:p-5 overflow-hidden font-sans"
                panel_class="relative w-full max-w-6xl h-[92vh] max-h-[900px] flex flex-col bg-[#171A20] text-[#C8CDD2] border border-[#C8CDD2]/30 shadow-2xl overflow-hidden"
            >
                {move || {
                    let exp_id = ui.active_experience_id.get();
                    let layer_id = ui.active_evidence_layer.get();
                    let exp = get_experience_by_id(&exp_id)
                        .or_else(|| get_experience_by_id("motorsport"));
                    let ev_id = exp
                        .and_then(|e| e.get("evidenceRecordId"))
                        .and_then(Value::as_str)
                        .unwrap_or("ev-motorsport");
                    let record = get_evidence_record(ev_id)
                        .or_else(|| get_evidence_record("ev-motorsport"));
                    let title = s(record, "title");
                    let layers = record.and_then(|r| r.get("layers"));
                    let current = layers.and_then(|l| l.get(&layer_id));
                    let layer_title = s(current, "title");
                    let provenance = s(current, "provenance");

                    let body = match layer_id.as_str() {
                        "architecture" => {
                            let ascii = s(current, "asciiDiagram");
                            let comps = current
                                .and_then(|c| c.get("components"))
                                .and_then(Value::as_array)
                                .cloned()
                                .unwrap_or_default();
                            view! {
                                <div class="space-y-4">
                                    <pre class="bg-[#0f1115] border border-zinc-700 p-4 font-mono text-xs text-zinc-200 overflow-x-auto">{ascii}</pre>
                                    <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
                                        {comps
                                            .into_iter()
                                            .map(|c| {
                                                view! {
                                                    <div class="bg-[#1c2027] border border-zinc-700 p-3.5 space-y-1">
                                                        <div class="flex items-center justify-between gap-2 text-xs">
                                                            <strong class="text-white">{s(Some(&c), "name")}</strong>
                                                            <span class="font-mono text-cyan-300">{s(Some(&c), "throughputOrLatency")}</span>
                                                        </div>
                                                        <p class="text-xs text-zinc-300">{s(Some(&c), "role")}</p>
                                                    </div>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                </div>
                            }
                            .into_any()
                        }
                        "algorithm" => {
                            let alg_name = s(current, "algorithmName");
                            let excerpts = current
                                .and_then(|c| c.get("codeExcerpts"))
                                .and_then(Value::as_array)
                                .cloned()
                                .unwrap_or_default();
                            view! {
                                <div class="space-y-4">
                                    <div class="bg-[#1c2027] border border-zinc-700 p-4">
                                        <span class="font-mono text-[10px] text-zinc-400 uppercase">"ALGORITHM"</span>
                                        <h3 class="text-base font-bold text-white">{alg_name}</h3>
                                    </div>
                                    {excerpts
                                        .into_iter()
                                        .map(|ex| {
                                            view! {
                                                <div class="bg-[#0e1014] border border-zinc-700 overflow-hidden font-mono text-xs">
                                                    <div class="px-3 py-1.5 bg-[#171a21] border-b border-zinc-800 text-cyan-300">
                                                        {s(Some(&ex), "filePath")}
                                                    </div>
                                                    <pre class="p-3 text-zinc-200 overflow-x-auto">{s(Some(&ex), "code")}</pre>
                                                </div>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }
                            .into_any()
                        }
                        "evidence" => {
                            let cmd = s(current, "reproducibleTestCommand");
                            let benches = current
                                .and_then(|c| c.get("benchmarks"))
                                .and_then(Value::as_array)
                                .cloned()
                                .unwrap_or_default();
                            let tests = current
                                .and_then(|c| c.get("passingTests"))
                                .and_then(Value::as_array)
                                .cloned()
                                .unwrap_or_default();
                            view! {
                                <div class="space-y-4">
                                    <div class="grid grid-cols-2 md:grid-cols-4 gap-2">
                                        {benches
                                            .into_iter()
                                            .map(|b| {
                                                view! {
                                                    <div class="bg-[#1c2027] border border-zinc-700 p-3">
                                                        <div class="text-[10px] font-mono text-zinc-400">{s(Some(&b), "metric")}</div>
                                                        <div class="text-lg font-bold text-white">{s(Some(&b), "observedValue")}</div>
                                                        <div class="text-[10px] text-emerald-400">{s(Some(&b), "status")}</div>
                                                    </div>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                    <div class="bg-black/60 border border-zinc-700 p-3 font-mono text-xs text-emerald-400">
                                        {format!("$ {cmd}")}
                                    </div>
                                    <div class="space-y-1 font-mono text-xs">
                                        {tests
                                            .into_iter()
                                            .take(8)
                                            .map(|t| {
                                                view! {
                                                    <div class="bg-[#13161c] border border-zinc-800 px-3 py-1.5 text-zinc-200">
                                                        {format!("PASS {}", s(Some(&t), "testName"))}
                                                    </div>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                </div>
                            }
                            .into_any()
                        }
                        "tradeoffs" => {
                            let chosen = current.and_then(|c| c.get("chosenApproach"));
                            let alts = current
                                .and_then(|c| c.get("alternativesEvaluated"))
                                .and_then(Value::as_array)
                                .cloned()
                                .unwrap_or_default();
                            view! {
                                <div class="space-y-4">
                                    <div class="bg-[#1c2027] border border-zinc-700 p-4 space-y-1">
                                        <span class="font-mono text-[10px] text-cyan-300 uppercase">"CHOSEN APPROACH"</span>
                                        <h3 class="text-base font-bold text-white">{s(chosen, "name")}</h3>
                                        <p class="text-xs text-zinc-300">{s(chosen, "justification")}</p>
                                    </div>
                                    <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
                                        {alts
                                            .into_iter()
                                            .map(|alt| {
                                                view! {
                                                    <div class="bg-[#1c2027] border border-zinc-700 p-4 space-y-2">
                                                        <h4 class="font-bold text-white text-sm">{s(Some(&alt), "name")}</h4>
                                                        <p class="text-xs text-amber-300">{s(Some(&alt), "rejectionReason")}</p>
                                                    </div>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                </div>
                            }
                            .into_any()
                        }
                        "source" => {
                            let files = current
                                .and_then(|c| c.get("verifiedFiles"))
                                .and_then(Value::as_array)
                                .cloned()
                                .unwrap_or_default();
                            let steps = slist(current, "howToVerifyLocally");
                            view! {
                                <div class="space-y-4">
                                    <div class="space-y-2">
                                        {files
                                            .into_iter()
                                            .map(|f| {
                                                view! {
                                                    <div class="bg-[#121418] border border-zinc-700 p-3 flex flex-wrap items-center justify-between gap-2 text-xs">
                                                        <div>
                                                            <strong class="text-white font-mono">{s(Some(&f), "fileName")}</strong>
                                                            <div class="text-zinc-400">{s(Some(&f), "purpose")}</div>
                                                        </div>
                                                        <a
                                                            href={s(Some(&f), "repoUrl")}
                                                            target="_blank"
                                                            rel="noreferrer"
                                                            class="px-2.5 py-1 bg-[#1f242c] border border-zinc-600 text-cyan-300 font-mono"
                                                        >
                                                            "VIEW ON GITHUB"
                                                        </a>
                                                    </div>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                    <div class="bg-black/60 border border-zinc-700 p-3 font-mono text-xs text-zinc-300 space-y-1">
                                        {steps
                                            .into_iter()
                                            .map(|st| view! { <div>{st}</div> })
                                            .collect_view()}
                                    </div>
                                </div>
                            }
                            .into_any()
                        }
                        _ => {
                            let objective = s(current, "objective");
                            let constraints = slist(current, "engineeringConstraints");
                            let invariants = slist(current, "invariants");
                            view! {
                                <div class="space-y-4">
                                    <div class="bg-[#1c2027] border border-zinc-700 p-4 space-y-1">
                                        <span class="font-mono text-[10px] text-cyan-300 uppercase">"PRIMARY OBJECTIVE"</span>
                                        <p class="text-sm text-zinc-200 leading-relaxed">{objective}</p>
                                    </div>
                                    <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
                                        <div class="bg-[#1c2027] border border-zinc-700 p-4 space-y-2">
                                            <h3 class="font-mono text-xs uppercase text-amber-300">"Engineering Constraints"</h3>
                                            <ul class="space-y-1 text-xs text-zinc-300">
                                                {constraints
                                                    .into_iter()
                                                    .map(|i| view! { <li>{format!("> {i}")}</li> })
                                                    .collect_view()}
                                            </ul>
                                        </div>
                                        <div class="bg-[#1c2027] border border-zinc-700 p-4 space-y-2">
                                            <h3 class="font-mono text-xs uppercase text-emerald-300">"System Invariants"</h3>
                                            <ul class="space-y-1 text-xs text-zinc-300">
                                                {invariants
                                                    .into_iter()
                                                    .map(|i| view! { <li>{format!("+ {i}")}</li> })
                                                    .collect_view()}
                                            </ul>
                                        </div>
                                    </div>
                                </div>
                            }
                            .into_any()
                        }
                    };

                    view! {
                        <>
                            <header class="flex flex-wrap items-center justify-between gap-3 px-4 sm:px-6 py-3.5 bg-[#121418] border-b border-[#C8CDD2]/20">
                                <div>
                                    <div class="font-mono text-[10px] text-cyan-300 uppercase">
                                        "FRONTIER DIRECTOR 2.0 // PROOF MODE (6 LAYERS)"
                                    </div>
                                    <h1 id="inspector-title" class="text-base sm:text-lg font-bold text-white">{title}</h1>
                                </div>
                                <div class="flex flex-wrap items-center gap-2">
                                    {experiences
                                        .iter()
                                        .map(|e| {
                                            let eid = s(Some(e), "id");
                                            let eid_click = eid.clone();
                                            let eid_cmp = eid.clone();
                                            view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| ui.active_experience_id.set(eid_click.clone())
                                                    class=move || {
                                                        if ui.active_experience_id.get() == eid_cmp {
                                                            "px-2.5 py-1 font-mono text-[11px] bg-[#D71D35] text-white font-semibold"
                                                        } else {
                                                            "px-2.5 py-1 font-mono text-[11px] bg-[#1c2027] text-zinc-300 hover:text-white"
                                                        }
                                                    }
                                                >
                                                    {eid.to_uppercase()}
                                                </button>
                                            }
                                        })
                                        .collect_view()}
                                    <button
                                        type="button"
                                        on:click=move |_| ui.inspector_open.set(false)
                                        class="px-2.5 py-1 text-zinc-300 hover:text-white border border-zinc-700"
                                        aria-label="Close Engineering Proof Inspector"
                                    >
                                        "X"
                                    </button>
                                </div>
                            </header>

                            <nav aria-label="Engineering Proof Layers" class="flex items-center overflow-x-auto bg-[#15171d] border-b border-[#C8CDD2]/15 px-4 py-2 gap-1.5">
                                {LAYER_TABS
                                    .iter()
                                    .map(|(id, label, key)| {
                                        let id_str = (*id).to_string();
                                        let id_cmp = id_str.clone();
                                        view! {
                                            <button
                                                type="button"
                                                on:click=move |_| ui.active_evidence_layer.set(id_str.clone())
                                                class=move || {
                                                    if ui.active_evidence_layer.get() == id_cmp {
                                                        "px-3 py-1.5 font-mono text-xs whitespace-nowrap bg-[#D71D35] text-white font-semibold"
                                                    } else {
                                                        "px-3 py-1.5 font-mono text-xs whitespace-nowrap bg-[#1c2027] text-zinc-300 hover:text-white"
                                                    }
                                                }
                                            >
                                                {format!("{label} [{key}]")}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </nav>

                            <div class="flex-1 overflow-y-auto p-4 sm:p-6 space-y-4">
                                <div class="flex flex-wrap items-center justify-between gap-2 border-b border-zinc-800 pb-3">
                                    <h2 class="text-lg font-bold text-white">{layer_title}</h2>
                                    <span class="px-2 py-0.5 text-[10px] font-mono bg-emerald-950/70 text-emerald-300 border border-emerald-600/40">
                                        {provenance}
                                    </span>
                                </div>
                                {body}
                            </div>

                            <footer class="flex flex-wrap items-center justify-between gap-2 px-5 py-2.5 bg-[#121418] border-t border-[#C8CDD2]/20 text-xs font-mono text-zinc-400">
                                <span>"PRESS 1-6 TO SWITCH LAYERS · ESC TO CLOSE"</span>
                                <a
                                    href={format!("/experience/{exp_id}/evidence?layer={layer_id}")}
                                    class="text-cyan-300 hover:underline"
                                >
                                    "OPEN FULL EVIDENCE PAGE ->"
                                </a>
                            </footer>
                        </>
                    }
                }}
            </WorldModalFrame>
        </Show>
    }
}
