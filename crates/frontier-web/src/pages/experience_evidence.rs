use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    IconArrowUpRight, IconChevronRight, VoxelBadge, VoxelBadgeTone, VoxelButton,
    VoxelButtonVariant, VoxelLampTone, VoxelPanel, VoxelPanelMaterial,
};
use crate::pages::not_found::NotFoundPage;
use frontier_core::frontier_director::{get_evidence_record, get_experience_by_id};
use leptos::prelude::*;
use leptos_router::hooks::{use_params_map, use_query_map};
use serde_json::Value;

const LAYER_TABS: &[(&str, &str)] = &[
    ("problem", "1. Problem & Invariants"),
    ("architecture", "2. Architecture & Flow"),
    ("algorithm", "3. Algorithm & Code"),
    ("evidence", "4. Test Proofs & Benchmarks"),
    ("tradeoffs", "5. Trade-offs & Alternatives"),
    ("source", "6. Verified Source Files"),
];

fn normalize_layer(raw: Option<&str>) -> &'static str {
    match raw {
        Some("architecture") => "architecture",
        Some("algorithm") => "algorithm",
        Some("evidence") => "evidence",
        Some("tradeoffs") => "tradeoffs",
        Some("source") => "source",
        _ => "problem",
    }
}

fn str_list(val: Option<&Value>, key: &str) -> Vec<String> {
    val.and_then(|v| v.get(key))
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
pub fn ExperienceEvidencePage() -> impl IntoView {
    let params = use_params_map();
    let query = use_query_map();

    move || {
        let slug = params.get().get("slug").unwrap_or_default();
        let Some(exp) = get_experience_by_id(&slug) else {
            return view! { <NotFoundPage /> }.into_any();
        };
        let ev_id = exp
            .get("evidenceRecordId")
            .and_then(Value::as_str)
            .unwrap_or("");
        let Some(record) = get_evidence_record(ev_id) else {
            return view! { <NotFoundPage /> }.into_any();
        };

        let active_layer = normalize_layer(query.get().get("layer").as_deref());
        let badge = exp
            .get("badge")
            .and_then(Value::as_str)
            .unwrap_or("MISSION")
            .to_string();
        let title = record
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let domain = record
            .get("domain")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let layers = record.get("layers");

        let layer_body = match active_layer {
            "architecture" => {
                let arch = layers.and_then(|l| l.get("architecture"));
                let l_title = arch
                    .and_then(|a| a.get("title"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let ascii = arch
                    .and_then(|a| a.get("asciiDiagram"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let comps = arch
                    .and_then(|a| a.get("components"))
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                view! {
                    <div class="space-y-6">
                        <div class="border-b border-[#1e3857] pb-3">
                            <span class="font-pixel text-[8px] text-amber-400 uppercase">"LAYER 2 OF 6"</span>
                            <h2 class="font-pixel text-base sm:text-lg text-white mt-1">{l_title}</h2>
                        </div>
                        <div class="voxel-data-screen p-4 font-mono text-xs overflow-x-auto">
                            <pre class="text-zinc-300 leading-tight">{ascii}</pre>
                        </div>
                        <div class="grid grid-cols-1 md:grid-cols-2 gap-4 font-mono">
                            {comps
                                .into_iter()
                                .map(|c| {
                                    view! {
                                        <div class="mc-slot-box p-3.5 space-y-1">
                                            <div class="flex flex-wrap items-center justify-between gap-2">
                                                <span class="font-bold text-white text-xs">{c.get("name").and_then(Value::as_str).unwrap_or("").to_string()}</span>
                                                <span class="text-[10px] text-cyan-400 font-bold">{c.get("throughputOrLatency").and_then(Value::as_str).unwrap_or("").to_string()}</span>
                                            </div>
                                            <p class="text-xs text-zinc-300">{c.get("role").and_then(Value::as_str).unwrap_or("").to_string()}</p>
                                            <div class="text-[10px] text-zinc-400 pt-1">{format!("Module: {}", c.get("technology").and_then(Value::as_str).unwrap_or(""))}</div>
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
                let alg = layers.and_then(|l| l.get("algorithm"));
                let alg_name = alg
                    .and_then(|a| a.get("algorithmName"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let time_c = alg
                    .and_then(|a| a.get("complexity"))
                    .and_then(|c| c.get("time"))
                    .and_then(Value::as_str)
                    .unwrap_or("—")
                    .to_string();
                let space_c = alg
                    .and_then(|a| a.get("complexity"))
                    .and_then(|c| c.get("space"))
                    .and_then(Value::as_str)
                    .unwrap_or("—")
                    .to_string();
                let formulas = alg
                    .and_then(|a| a.get("mathematicalFormulas"))
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let excerpts = alg
                    .and_then(|a| a.get("codeExcerpts"))
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                view! {
                    <div class="space-y-6">
                        <div class="border-b border-[#1e3857] pb-3">
                            <span class="font-pixel text-[8px] text-amber-400 uppercase">"LAYER 3 OF 6"</span>
                            <h2 class="font-pixel text-base sm:text-lg text-white mt-1">{alg_name}</h2>
                            <div class="font-mono text-xs text-zinc-400 mt-1">
                                "Complexity: "
                                <strong class="text-emerald-400">{format!("Time {time_c}")}</strong>
                                " | "
                                <strong class="text-emerald-400">{format!("Space {space_c}")}</strong>
                            </div>
                        </div>
                        <div class="space-y-4">
                            <h3 class="font-pixel text-xs text-cyan-400 uppercase">"FORMULATIONS"</h3>
                            <div class="grid grid-cols-1 gap-3 font-mono">
                                {formulas
                                    .into_iter()
                                    .map(|f| {
                                        view! {
                                            <div class="mc-slot-box p-4 space-y-1.5">
                                                <div class="text-xs font-bold text-cyan-400">{f.get("name").and_then(Value::as_str).unwrap_or("").to_string()}</div>
                                                <div class="font-mono text-xs text-white bg-black/60 p-2.5 border border-[#2b3340] overflow-x-auto">
                                                    {f.get("latexOrNotation").and_then(Value::as_str).unwrap_or("").to_string()}
                                                </div>
                                                <p class="text-[11px] text-zinc-400">{f.get("explanation").and_then(Value::as_str).unwrap_or("").to_string()}</p>
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                            <h3 class="font-pixel text-xs text-amber-400 uppercase pt-2">"CORE CODE ALGORITHM"</h3>
                            <div class="voxel-data-screen p-4 overflow-x-auto space-y-4">
                                {excerpts
                                    .into_iter()
                                    .map(|ex| {
                                        let hdr = format!(
                                            "{} ({}-{})",
                                            ex.get("fileName").and_then(Value::as_str).unwrap_or(""),
                                            ex.get("startLine").and_then(Value::as_u64).unwrap_or(0),
                                            ex.get("endLine").and_then(Value::as_u64).unwrap_or(0)
                                        );
                                        let code = ex.get("code").and_then(Value::as_str).unwrap_or("").to_string();
                                        view! {
                                            <div class="space-y-1">
                                                <div class="text-[10px] font-pixel text-cyan-400">{hdr}</div>
                                                <pre class="text-emerald-400 text-xs font-mono leading-relaxed"><code>{code}</code></pre>
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                    </div>
                }
                .into_any()
            }
            "evidence" => {
                let ev = layers.and_then(|l| l.get("evidence"));
                let benchmarks = ev
                    .and_then(|e| e.get("benchmarks"))
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let tests = ev
                    .and_then(|e| e.get("passingTests"))
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let cmd = ev
                    .and_then(|e| e.get("reproducibleTestCommand"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                view! {
                    <div class="space-y-6">
                        <div class="border-b border-[#1e3857] pb-3">
                            <span class="font-pixel text-[8px] text-amber-400 uppercase">"LAYER 4 OF 6"</span>
                            <h2 class="font-pixel text-base sm:text-lg text-white mt-1">"Verified Test Proofs & Benchmarks"</h2>
                        </div>
                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4 font-mono">
                            {benchmarks
                                .into_iter()
                                .map(|b| {
                                    view! {
                                        <div class="mc-slot-box p-4 space-y-1">
                                            <div class="text-[10px] text-zinc-400 uppercase">{b.get("metric").and_then(Value::as_str).unwrap_or("").to_string()}</div>
                                            <div class="font-pixel text-sm text-emerald-400">{b.get("observedValue").and_then(Value::as_str).unwrap_or("").to_string()}</div>
                                            <div class="text-xs text-zinc-300">{format!("Target Budget: {}", b.get("targetBudget").and_then(Value::as_str).unwrap_or(""))}</div>
                                            <div class="flex items-center justify-between text-[9px] text-zinc-400 pt-1">
                                                <span class="font-pixel text-[8px] text-emerald-400">{b.get("status").and_then(Value::as_str).unwrap_or("").to_string()}</span>
                                                <span>{b.get("provenance").and_then(Value::as_str).unwrap_or("").to_string()}</span>
                                            </div>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                        <div class="space-y-3 pt-2 font-mono">
                            <div class="flex flex-wrap items-center justify-between gap-2">
                                <h3 class="font-pixel text-xs text-cyan-400 uppercase">"PASSING AUTOMATED TESTS"</h3>
                                <code class="text-[10px] text-amber-300 bg-black/60 px-2 py-0.5 border border-zinc-800 break-all">{cmd}</code>
                            </div>
                            <div class="space-y-2">
                                {tests
                                    .into_iter()
                                    .map(|pt| {
                                        view! {
                                            <div class="mc-slot-box p-3 flex flex-wrap items-center justify-between gap-2">
                                                <div>
                                                    <div class="font-bold text-white text-xs">{pt.get("testName").and_then(Value::as_str).unwrap_or("").to_string()}</div>
                                                    <div class="text-[10px] text-zinc-400">{format!("Duration: {} ms", pt.get("durationMs").and_then(Value::as_f64).unwrap_or(0.0))}</div>
                                                </div>
                                                <div class="font-pixel text-[9px] text-emerald-400 bg-emerald-950/60 px-2 py-0.5 border border-emerald-800">"PASS"</div>
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                    </div>
                }
                .into_any()
            }
            "tradeoffs" => {
                let tf = layers.and_then(|l| l.get("tradeoffs"));
                let chosen = tf.and_then(|t| t.get("chosenApproach"));
                let alts = tf
                    .and_then(|t| t.get("alternativesEvaluated"))
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                view! {
                    <div class="space-y-6">
                        <div class="border-b border-[#1e3857] pb-3">
                            <span class="font-pixel text-[8px] text-amber-400 uppercase">"LAYER 5 OF 6"</span>
                            <h2 class="font-pixel text-base sm:text-lg text-white mt-1">"Architectural Trade-offs & Alternatives"</h2>
                        </div>
                        <div class="space-y-4 font-mono">
                            <div class="mc-slot-box p-4 space-y-2 border-l-4 border-l-amber-400">
                                <div class="flex flex-wrap items-center justify-between gap-2">
                                    <span class="font-bold text-white text-xs">{chosen.and_then(|c| c.get("name")).and_then(Value::as_str).unwrap_or("").to_string()}</span>
                                    <VoxelBadge tone=VoxelBadgeTone::Gold>"CHOSEN APPROACH"</VoxelBadge>
                                </div>
                                <p class="text-xs text-zinc-300">{chosen.and_then(|c| c.get("justification")).and_then(Value::as_str).unwrap_or("").to_string()}</p>
                            </div>
                            <h3 class="font-pixel text-xs text-amber-400 uppercase pt-2">"ALTERNATIVES EVALUATED"</h3>
                            <div class="space-y-3">
                                {alts
                                    .into_iter()
                                    .map(|alt| {
                                        view! {
                                            <div class="mc-slot-box p-4 space-y-2">
                                                <div class="font-bold text-white text-xs">{alt.get("name").and_then(Value::as_str).unwrap_or("").to_string()}</div>
                                                <div class="p-2.5 bg-black/50 border border-[#2b3340] text-[11px] text-zinc-400">
                                                    <strong class="text-red-400">"Rejection Reason: "</strong>
                                                    {alt.get("rejectionReason").and_then(Value::as_str).unwrap_or("").to_string()}
                                                </div>
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                    </div>
                }
                .into_any()
            }
            "source" => {
                let files = layers
                    .and_then(|l| l.get("source"))
                    .and_then(|s| s.get("verifiedFiles"))
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                view! {
                    <div class="space-y-6">
                        <div class="border-b border-[#1e3857] pb-3">
                            <span class="font-pixel text-[8px] text-amber-400 uppercase">"LAYER 6 OF 6"</span>
                            <h2 class="font-pixel text-base sm:text-lg text-white mt-1">"Audited Git Source Files"</h2>
                        </div>
                        <div class="grid grid-cols-1 md:grid-cols-2 gap-4 font-mono">
                            {files
                                .into_iter()
                                .map(|file| {
                                    let repo = file.get("repoUrl").and_then(Value::as_str).unwrap_or("https://github.com/T-Bone47").to_string();
                                    view! {
                                        <div class="mc-slot-box p-4 space-y-1.5">
                                            <div class="flex items-center justify-between gap-2">
                                                <span class="font-pixel text-[10px] text-white break-all">{file.get("fileName").and_then(Value::as_str).unwrap_or("").to_string()}</span>
                                                <a href=repo target="_blank" rel="noopener noreferrer" class="text-cyan-400 hover:underline flex items-center gap-1 text-[11px] shrink-0">
                                                    <span>"GitHub"</span>
                                                    <IconArrowUpRight class="w-3 h-3" />
                                                </a>
                                            </div>
                                            <div class="text-[10px] text-zinc-400 break-all">
                                                {format!("{} ({})", file.get("relativePath").and_then(Value::as_str).unwrap_or(""), file.get("lines").and_then(Value::as_str).unwrap_or(""))}
                                            </div>
                                            <p class="text-xs text-zinc-300 pt-1">{file.get("purpose").and_then(Value::as_str).unwrap_or("").to_string()}</p>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                }
                .into_any()
            }
            _ => {
                let prob = layers.and_then(|l| l.get("problem"));
                let p_title = prob
                    .and_then(|p| p.get("title"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let obj = prob
                    .and_then(|p| p.get("objective"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let constraints = str_list(prob, "engineeringConstraints");
                let invariants = str_list(prob, "invariants");
                view! {
                    <div class="space-y-6">
                        <div class="border-b border-[#1e3857] pb-3">
                            <span class="font-pixel text-[8px] text-amber-400 uppercase">"LAYER 1 OF 6"</span>
                            <h2 class="font-pixel text-base sm:text-lg text-white mt-1">{p_title}</h2>
                        </div>
                        <div class="mc-slot-box p-4 space-y-1.5 font-mono">
                            <h3 class="text-xs font-bold uppercase text-cyan-400">"OBJECTIVE"</h3>
                            <p class="text-xs text-zinc-200 leading-relaxed">{obj}</p>
                        </div>
                        <div class="grid grid-cols-1 md:grid-cols-2 gap-5 font-mono">
                            <div class="mc-slot-box p-4 space-y-2">
                                <h3 class="text-xs font-bold uppercase text-amber-400">"ENGINEERING CONSTRAINTS"</h3>
                                <ul class="space-y-1.5 text-xs text-zinc-300">
                                    {constraints.into_iter().map(|c| view! { <li class="flex items-start gap-2"><span class="text-amber-400">">"</span><span>{c}</span></li> }).collect_view()}
                                </ul>
                            </div>
                            <div class="mc-slot-box p-4 space-y-2">
                                <h3 class="text-xs font-bold uppercase text-emerald-400">"SYSTEM INVARIANTS"</h3>
                                <ul class="space-y-1.5 text-xs text-zinc-300">
                                    {invariants.into_iter().map(|inv| view! { <li class="flex items-start gap-2"><span class="text-emerald-400 font-bold">"✓"</span><span>{inv}</span></li> }).collect_view()}
                                </ul>
                            </div>
                        </div>
                    </div>
                }
                .into_any()
            }
        };

        view! {
            <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 font-sans selection:bg-[#ff8000] selection:text-white">
                <PortfolioNav />
                <RedstoneStatusBar
                    status="UNREDACTED AUDIT"
                    location=format!("PROOF INSPECTOR: {}", active_layer.to_uppercase())
                    badge_text="OVERVIEW"
                    badge_label="MISSION DETAIL"
                    badge_href=format!("/experience/{slug}")
                />

                <main id="main-content" class="flex-1 max-w-6xl w-full mx-auto px-3 sm:px-6 py-8 sm:py-10 space-y-8">
                    <div class="flex flex-wrap items-center justify-between gap-2 text-xs font-mono text-zinc-400">
                        <div class="flex flex-wrap items-center gap-2">
                            <a href="/experience" class="hover:text-amber-400">"EXPERIENCE BOARD"</a>
                            <span>"/"</span>
                            <a href=format!("/experience/{slug}") class="hover:text-amber-400 uppercase">{badge.clone()}</a>
                            <span>"/"</span>
                            <span class="text-amber-400 font-bold uppercase">"6-LAYER PROOF INSPECTOR"</span>
                        </div>
                        <a href=format!("/experience/{slug}") class="text-zinc-400 hover:text-white flex items-center gap-1 text-[11px]">
                            <span>"SHOWCASE OVERVIEW"</span>
                            <IconChevronRight class="w-3.5 h-3.5" />
                        </a>
                    </div>

                    <VoxelPanel
                        material=VoxelPanelMaterial::Iron
                        title=format!("TECHNICAL BLUEPRINT ARCHIVE // {}", title.to_uppercase())
                        title_lamp=VoxelLampTone::Emerald
                    >
                        <div class="space-y-4">
                            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                <div class="space-y-1">
                                    <span class="font-pixel text-[8px] text-amber-400 uppercase">{domain}</span>
                                    <h1 class="font-pixel text-xl sm:text-3xl text-white tracking-wide uppercase mc-text-shadow leading-snug">
                                        {title}
                                    </h1>
                                </div>
                                <VoxelButton variant=VoxelButtonVariant::Gold href="/world">
                                    "OPEN IN 3D WORLD"
                                </VoxelButton>
                            </div>

                            <p class="text-xs sm:text-sm font-mono text-zinc-300 max-w-4xl leading-relaxed">
                                "Every technical layer below is cross-referenced with genuine source code, mathematical derivations, and automated unit tests running in continuous integration."
                            </p>

                            <nav aria-label="Evidence Layers" class="flex items-center gap-1.5 overflow-x-auto pt-3 border-t border-[#252a36]">
                                {LAYER_TABS
                                    .iter()
                                    .map(|(id, label)| {
                                        let is_active = active_layer == *id;
                                        let href = format!("/experience/{slug}/evidence?layer={id}");
                                        let cls = if is_active {
                                            "flex items-center gap-2 px-3 py-1.5 font-pixel text-[9px] uppercase whitespace-nowrap transition-all border-2 bg-[#d71d35] text-white border-white shadow-md mc-text-shadow"
                                        } else {
                                            "flex items-center gap-2 px-3 py-1.5 font-pixel text-[9px] uppercase whitespace-nowrap transition-all border-2 bg-[#181d24] text-zinc-400 border-[#2b3340] hover:text-white hover:bg-[#202730]"
                                        };
                                        view! {
                                            <a href=href aria-current=is_active.then_some("page") class=cls>
                                                {*label}
                                            </a>
                                        }
                                    })
                                    .collect_view()}
                            </nav>
                        </div>
                    </VoxelPanel>

                    <VoxelPanel
                        material=VoxelPanelMaterial::Blueprint
                        title=format!("LAYER INSPECTOR: {} // AUDIT-{}", active_layer.to_uppercase(), badge.to_uppercase())
                        title_lamp=VoxelLampTone::Cyan
                    >
                        {layer_body}
                    </VoxelPanel>
                </main>

                <PortfolioFooter />
            </div>
        }
        .into_any()
    }
}
