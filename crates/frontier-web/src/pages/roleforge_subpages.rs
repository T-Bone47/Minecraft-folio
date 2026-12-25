use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelLampTone, VoxelPanel, VoxelPanelMaterial,
};
use crate::pages::download_text_file;
use crate::pages::not_found::NotFoundPage;
use frontier_core::defense::{
    build_defense_trace_spans, get_all_defense_tracks, get_default_parameters, get_defense_track,
    run_counterfactual_comparison,
};
use frontier_core::roleforge::{
    VisitorTimeBudget, assert_evidence_graph_integrity, compile_mission_v2,
    create_requirements_from_preset, curated_role_presets, engineering_evidence_graph,
    generate_evidence_manifest, generate_evidence_passport, get_role_preset_by_slug,
};
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use serde_json::Value;

#[component]
pub fn DefenseArenaPage() -> impl IntoView {
    let tracks = get_all_defense_tracks();
    view! { <DefenseArenaView initial_track_id=tracks.first().map(|t| t.id.clone()).unwrap_or_else(|| "systems-reliability".to_string()) /> }
}

/// Serializes a JSON defense option value (`2`, `"monotone-pchip"`, etc.) for HTML `<option value>`.
pub fn defense_option_value_key(val: &Value) -> String {
    match val {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

/// Restores the original typed JSON `Value` (preserving numeric values like `2`, `10`, `50`)
/// matching a selected HTML `<option value>` string.
pub fn parse_defense_select_value(options: &[Value], raw: &str) -> Value {
    options
        .iter()
        .filter_map(|o| o.get("value"))
        .find(|v| defense_option_value_key(v) == raw)
        .cloned()
        .unwrap_or_else(|| Value::String(raw.to_string()))
}

#[component]
pub fn DefenseTrackPage() -> impl IntoView {
    let params = use_params_map();
    move || {
        let track = params.get().get("track").unwrap_or_default();
        if get_defense_track(&track).is_none() {
            view! { <NotFoundPage /> }.into_any()
        } else {
            view! { <DefenseArenaView initial_track_id=track /> }.into_any()
        }
    }
}

#[component]
fn DefenseArenaView(initial_track_id: String) -> impl IntoView {
    let tracks = get_all_defense_tracks();
    let active_track_id = RwSignal::new(initial_track_id.clone());
    let cf_params = RwSignal::new(get_default_parameters(&initial_track_id));
    let run_seq = RwSignal::new(1_u32);

    let comparison = Memo::new(move |_| {
        let _ = run_seq.get();
        let tid = active_track_id.get();
        let base = get_default_parameters(&tid);
        let cf = cf_params.get();
        run_counterfactual_comparison(&tid, &base, &cf, Some("manual-counterfactual"))
    });

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="DEFENSE: ARMED"
                location="COUNTERFACTUAL SIMULATOR"
                badge_text="3 TRACKS"
                badge_label="INVARIANTS"
                badge_href="/roleforge"
            />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap items-center gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Red>"ROLEFORGE // DEFENSE ARENA"</VoxelBadge>
                        <VoxelBadge tone=VoxelBadgeTone::Amber>"DETERMINISTIC COUNTERFACTUALS"</VoxelBadge>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">
                        "DEFENSE ARENA 2.0"
                    </h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300 max-w-3xl bg-black/40 p-3 border-l-2 border-red-500">
                        "Stress-test systems reliability, spatial lap-delta discretization, and ML leakage boundaries under counterfactual parameter changes. All runs execute locally with zero fabricated external metrics."
                    </p>
                </header>

                <div class="flex flex-wrap gap-2">
                    {tracks.into_iter().map(|t| {
                        let tid = t.id.clone();
                        let tid_cmp = t.id.clone();
                        view! {
                            <a
                                href=format!("/roleforge/defense/{}", t.id)
                                on:click=move |_| {
                                    let _ = active_track_id.try_set(tid.clone());
                                    let _ = cf_params.try_set(get_default_parameters(&tid));
                                }
                                class=move || if active_track_id.get() == tid_cmp {
                                    "voxel-btn voxel-btn-red px-3 py-1.5 text-[10px] font-pixel"
                                } else {
                                    "voxel-btn px-3 py-1.5 text-[10px] font-pixel"
                                }
                            >
                                {t.short_title.clone()}
                            </a>
                        }
                    }).collect_view()}
                </div>

                {move || {
                    let tid = active_track_id.get();
                    let Some(meta) = get_defense_track(&tid) else {
                        return view! { <div class="text-red-300 font-mono text-xs">"Unknown track"</div> }.into_any();
                    };

                    view! {
                        <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 min-w-0">
                            <VoxelPanel material=VoxelPanelMaterial::Deepslate title="COUNTERFACTUAL PARAMETERS" title_lamp=VoxelLampTone::Amber class="lg:col-span-5 min-w-0">
                                <div class="space-y-4 font-mono text-xs">
                                    <h2 class="font-pixel text-[10px] text-white uppercase">{meta.title.clone()}</h2>
                                    {meta.parameters.iter().map(|p| {
                                        let pid = p.id.clone();
                                        let pid_val = p.id.clone();
                                        let pname = p.name.clone();
                                        let ptype = p.param_type.clone();
                                        let opts = p.extra.get("options").and_then(Value::as_array).cloned().unwrap_or_default();
                                        if ptype == "select" && !opts.is_empty() {
                                            let opts_for_change = opts.clone();
                                            let test_id = format!("defense-select-{pid}");
                                            view! {
                                                <label class="block space-y-1">
                                                    <span class="text-zinc-300">{pname}</span>
                                                    <select
                                                        data-testid=test_id
                                                        class="w-full bg-[#101216] border border-[#3f4756] p-1.5 text-zinc-100"
                                                        prop:value=move || cf_params.get().get(&pid_val).map(defense_option_value_key).unwrap_or_default()
                                                        on:change=move |ev| {
                                                            let raw = event_target_value(&ev);
                                                            let typed = parse_defense_select_value(&opts_for_change, &raw);
                                                            let _ = cf_params.try_update(|obj| {
                                                                if let Some(map) = obj.as_object_mut() {
                                                                    map.insert(pid.clone(), typed);
                                                                }
                                                            });
                                                        }
                                                    >
                                                        {opts.into_iter().map(|o| {
                                                            let ov = o.get("value").map(defense_option_value_key).unwrap_or_default();
                                                            let ol = o.get("label").and_then(Value::as_str).unwrap_or(&ov).to_string();
                                                            view! { <option value=ov>{ol}</option> }
                                                        }).collect_view()}
                                                    </select>
                                                </label>
                                            }.into_any()
                                        } else {
                                            let min_v = p.extra.get("min").and_then(Value::as_f64).unwrap_or(0.0);
                                            let max_v = p.extra.get("max").and_then(Value::as_f64).unwrap_or(100.0);
                                            let step_v = p.extra.get("step").and_then(Value::as_f64).unwrap_or(1.0);
                                            let pid_label = pid_val.clone();
                                            view! {
                                                <label class="block space-y-1">
                                                    <span class="flex justify-between text-zinc-300">
                                                        <span>{pname}</span>
                                                        <span class="text-cyan-300">{move || cf_params.get().get(&pid_label).map(|v| v.to_string()).unwrap_or_default()}</span>
                                                    </span>
                                                    <input
                                                        type="range"
                                                        min=min_v.to_string() max=max_v.to_string() step=step_v.to_string()
                                                        class="w-full accent-red-400"
                                                        prop:value=move || cf_params.get().get(&pid_val).and_then(Value::as_f64).unwrap_or(min_v).to_string()
                                                        on:input=move |ev| {
                                                            if let Ok(n) = event_target_value(&ev).parse::<f64>() {
                                                                let _ = cf_params.try_update(|obj| {
                                                                    if let Some(map) = obj.as_object_mut() {
                                                                        map.insert(pid.clone(), serde_json::json!(n));
                                                                    }
                                                                });
                                                            }
                                                        }
                                                    />
                                                </label>
                                            }.into_any()
                                        }
                                    }).collect_view()}
                                    <button
                                        type="button"
                                        data-testid="defense-run-btn"
                                        on:click=move |_| { let _ = run_seq.try_update(|n| *n += 1); }
                                        class="voxel-btn voxel-btn-red w-full py-2 text-[10px] font-pixel"
                                    >
                                        "RUN COUNTERFACTUAL"
                                    </button>
                                </div>
                            </VoxelPanel>

                            <VoxelPanel material=VoxelPanelMaterial::Carbon title="BASELINE VS COUNTERFACTUAL" title_lamp=VoxelLampTone::Emerald class="lg:col-span-7 min-w-0">
                                {move || {
                                    let run_n = run_seq.get();
                                    let comp = comparison.get();
                                    let spans = build_defense_trace_spans(&comp.counterfactual);
                                    view! {
                                        <div class="space-y-4 font-mono text-xs">
                                            <h2 class="font-pixel text-[10px] text-white uppercase">{format!("Comparison Result (Run #{run_n})")}</h2>
                                            <div class="p-3 bg-[#121418] border border-amber-400/50 text-amber-200">{comp.conclusion}</div>
                                            <div class="overflow-x-auto max-w-full">
                                                <table class="w-full min-w-[460px] text-left border-collapse">
                                                    <thead>
                                                        <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px] uppercase">
                                                            <th class="py-1.5 pr-2">"Metric"</th>
                                                            <th class="py-1.5 pr-2">"Base"</th>
                                                            <th class="py-1.5 pr-2">"CF"</th>
                                                            <th class="py-1.5">"Delta"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {comp.metric_deltas.into_values().map(|d| view! {
                                                            <tr class="border-b border-[#222730]">
                                                                <td class="py-1.5 pr-2 text-zinc-200">{d.label}</td>
                                                                <td class="py-1.5 pr-2 text-zinc-400">{format!("{:.2} {}", d.baseline_val, d.unit)}</td>
                                                                <td class="py-1.5 pr-2 text-cyan-300">{format!("{:.2} {}", d.counterfactual_val, d.unit)}</td>
                                                                <td class=if d.improved { "py-1.5 text-emerald-300" } else { "py-1.5 text-amber-300" }>
                                                                    {format!("{:+.2} {}", d.delta, d.unit)}
                                                                </td>
                                                            </tr>
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            </div>
                                            <div class="space-y-1.5">
                                                <h3 class="font-pixel text-[10px] text-cyan-300 uppercase">"Invariant Audit"</h3>
                                                {comp.counterfactual.invariants.into_iter().map(|inv| view! {
                                                    <div class=if inv.passed { "p-2 border border-emerald-500/40 bg-emerald-950/20 text-emerald-200" } else { "p-2 border border-red-500/40 bg-red-950/20 text-red-200" }>
                                                        {format!("[{}] {} ({})", if inv.passed { "PASS" } else { "FAIL" }, inv.name, inv.actual_value)}
                                                    </div>
                                                }).collect_view()}
                                            </div>
                                            <div class="text-[10px] text-zinc-400">{format!("Recorded {} deterministic trace spans", spans.len())}</div>
                                        </div>
                                    }
                                }}
                            </VoxelPanel>
                        </div>
                    }.into_any()
                }}
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn RoleForgeMissionPage() -> impl IntoView {
    let params = use_params_map();
    move || {
        let mission_id = params
            .get()
            .get("id")
            .unwrap_or_else(|| "default".to_string());
        let presets = curated_role_presets();
        let preset_opt = if mission_id == "default" {
            presets.first()
        } else {
            presets
                .iter()
                .find(|p| p.slug == mission_id || p.id == mission_id)
        };
        let Some(preset) = preset_opt else {
            return view! { <NotFoundPage /> }.into_any();
        };
        let reqs = create_requirements_from_preset(preset);
        let mission = compile_mission_v2(
            &preset.title,
            &mission_id,
            &reqs,
            VisitorTimeBudget::Professional5m,
            None,
            None,
        );

        view! {
            <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
                <PortfolioNav />
                <RedstoneStatusBar />
                <main id="main-content" class="flex-1 w-full max-w-5xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                    <header class="space-y-2">
                        <VoxelBadge tone=VoxelBadgeTone::Gold>"ROLEFORGE // MISSION OPTIMIZER V2"</VoxelBadge>
                        <h1 class="font-pixel text-xl sm:text-2xl text-white mc-text-shadow uppercase">{format!("MISSION: {}", mission.role_title)}</h1>
                    </header>
                    <VoxelPanel material=VoxelPanelMaterial::Carbon title="COMPILED STEPS" title_lamp=VoxelLampTone::Emerald>
                        <div class="space-y-3 font-mono text-xs">
                            <h2 class="font-pixel text-[10px] text-cyan-300 uppercase">
                                {format!("{}s / {}s · {:.1}m campus route", mission.total_duration_seconds, mission.optimization_audit.budget_seconds, mission.optimization_audit.routing_distance_meters)}
                            </h2>
                            {mission.steps.into_iter().map(|s| view! {
                                <div class="p-3 bg-[#121418] border border-[#2d333d] space-y-1">
                                    <div class="font-pixel text-[10px] text-white">{format!("{}. {}", s.step_index + 1, s.title)}</div>
                                    <div class="text-zinc-300">{s.role_explanation}</div>
                                    <div class="text-[10px] text-amber-300">{format!("Facility: {} · {}s", s.facility_id, s.estimated_duration_seconds)}</div>
                                </div>
                            }).collect_view()}
                        </div>
                    </VoxelPanel>
                </main>
                <PortfolioFooter />
            </div>
        }.into_any()
    }
}

#[component]
pub fn RoleForgeRolePage() -> impl IntoView {
    let params = use_params_map();
    move || {
        let slug = params.get().get("slug").unwrap_or_default();
        let Some(preset) = get_role_preset_by_slug(&slug) else {
            return view! { <NotFoundPage /> }.into_any();
        };
        let reqs = create_requirements_from_preset(preset);
        let mission = compile_mission_v2(
            &preset.title,
            &preset.slug,
            &reqs,
            preset.default_budget,
            Some(&preset.recommended_guide_npc_id),
            None,
        );

        view! {
            <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
                <PortfolioNav />
                <RedstoneStatusBar />
                <main id="main-content" class="flex-1 w-full max-w-5xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                    <header class="space-y-2">
                        <VoxelBadge tone=VoxelBadgeTone::Cyan>{preset.discipline.clone()}</VoxelBadge>
                        <h1 class="font-pixel text-xl sm:text-2xl text-white mc-text-shadow uppercase">{preset.title.clone()}</h1>
                        <p class="font-mono text-xs text-zinc-300">{preset.description.clone()}</p>
                    </header>
                    <VoxelPanel material=VoxelPanelMaterial::Carbon title="COMPILED EVIDENCE PROFILE" title_lamp=VoxelLampTone::Cyan>
                        <div class="space-y-3 font-mono text-xs">
                            <h2 class="font-pixel text-[10px] text-amber-300 uppercase">"Matched Requirements"</h2>
                            <div class="overflow-x-auto max-w-full">
                                <table class="w-full min-w-[460px] text-left border-collapse">
                                    <thead>
                                        <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px]">
                                            <th class="py-1.5 pr-2">"Skill"</th>
                                            <th class="py-1.5 pr-2">"Priority"</th>
                                            <th class="py-1.5">"Evidence Strength"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {mission.matched_requirements.into_iter().map(|m| view! {
                                            <tr class="border-b border-[#222730]">
                                                <td class="py-1.5 pr-2 text-zinc-100">{m.requirement.skill_name}</td>
                                                <td class="py-1.5 pr-2 text-amber-300">{m.requirement.priority.as_str()}</td>
                                                <td class="py-1.5 text-emerald-300">{format!("{:?}", m.strength)}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    </VoxelPanel>
                </main>
                <PortfolioFooter />
            </div>
        }.into_any()
    }
}

#[component]
pub fn RoleForgePassportPage() -> impl IntoView {
    let passport = generate_evidence_passport(curated_role_presets().first());
    let passport_json = serde_json::to_string_pretty(&passport).unwrap_or_default();

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar />
            <main id="main-content" class="flex-1 w-full max-w-6xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <VoxelBadge tone=VoxelBadgeTone::Emerald>"ROLEFORGE // EVIDENCE PASSPORT"</VoxelBadge>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">"EVIDENCE PASSPORT"</h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300">{passport.executive_summary}</p>
                    <button
                        type="button"
                        on:click=move |_| download_text_file("evidence-passport.json", "application/json", &passport_json)
                        class="voxel-btn voxel-btn-cyan px-3 py-1.5 text-[10px] font-pixel"
                    >
                        "DOWNLOAD PASSPORT JSON"
                    </button>
                </header>

                <VoxelPanel material=VoxelPanelMaterial::Carbon title="PINNED REPOSITORIES" title_lamp=VoxelLampTone::Cyan>
                    <div class="space-y-2">
                        <h2 class="font-pixel text-[10px] text-white uppercase">{format!("{} Verified Nodes (Avg Integrity {:.1}%)", passport.manifest.summary.total_nodes, passport.manifest.summary.average_integrity_score * 100.0)}</h2>
                        <div class="overflow-x-auto max-w-full">
                            <table class="w-full min-w-[540px] text-left font-mono text-xs border-collapse">
                                <thead>
                                    <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px] uppercase">
                                        <th class="py-2 pr-3">"Repository"</th>
                                        <th class="py-2 pr-3">"Commit"</th>
                                        <th class="py-2 pr-3">"Stack"</th>
                                        <th class="py-2">"Nodes"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {passport.verified_repositories.into_iter().map(|r| view! {
                                        <tr class="border-b border-[#222730]">
                                            <td class="py-2 pr-3 text-cyan-300"><a href=r.url target="_blank" rel="noopener noreferrer" class="hover:underline">{r.name}</a></td>
                                            <td class="py-2 pr-3 text-amber-300">{r.commit_sha.chars().take(10).collect::<String>()}</td>
                                            <td class="py-2 pr-3 text-zinc-300">{r.primary_stack}</td>
                                            <td class="py-2 text-emerald-300">{r.node_count}</td>
                                        </tr>
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    </div>
                </VoxelPanel>

                <VoxelPanel material=VoxelPanelMaterial::Deepslate title="DISCLOSED BOUNDARIES" title_lamp=VoxelLampTone::Amber>
                    <div class="space-y-2 font-mono text-xs">
                        <h2 class="font-pixel text-[10px] text-amber-300 uppercase">"Known Scope Limits"</h2>
                        {passport.disclosed_boundaries.into_iter().map(|b| view! {
                            <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                <span class="text-white font-bold">{format!("{}: ", b.project)}</span>
                                <span class="text-zinc-300">{b.boundary}</span>
                            </div>
                        }).collect_view()}
                    </div>
                </VoxelPanel>
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn RoleForgeReviewPage() -> impl IntoView {
    let graph = engineering_evidence_graph();
    let (ok, problems) = assert_evidence_graph_integrity(graph);
    let manifest = generate_evidence_manifest(graph);

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar />
            <main id="main-content" class="flex-1 w-full max-w-6xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                <header class="space-y-2">
                    <VoxelBadge tone=if ok { VoxelBadgeTone::Emerald } else { VoxelBadgeTone::Red }>
                        {if ok { "GRAPH INTEGRITY: PASS" } else { "GRAPH INTEGRITY: ISSUES" }}
                    </VoxelBadge>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">"ROLEFORGE REVIEW BOARD"</h1>
                    <p class="font-mono text-xs text-zinc-300">{format!("{} evidence nodes audited · {} integrity issues", manifest.nodes.len(), problems.len())}</p>
                </header>
                <VoxelPanel material=VoxelPanelMaterial::Carbon title="EVIDENCE AUDIT MATRIX" title_lamp=VoxelLampTone::Emerald>
                    <div class="space-y-2">
                        <h2 class="font-pixel text-[10px] text-white uppercase">"Node Verification Records"</h2>
                        <div class="overflow-x-auto max-w-full">
                            <table class="w-full min-w-[580px] text-left font-mono text-xs border-collapse">
                                <thead>
                                    <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px] uppercase">
                                        <th class="py-2 pr-3">"Node"</th>
                                        <th class="py-2 pr-3">"Project"</th>
                                        <th class="py-2 pr-3">"Status"</th>
                                        <th class="py-2">"Checks"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {manifest.nodes.into_iter().map(|n| view! {
                                        <tr class="border-b border-[#222730]">
                                            <td class="py-2 pr-3 text-zinc-100">{n.title}</td>
                                            <td class="py-2 pr-3 text-cyan-300">{n.project_id}</td>
                                            <td class="py-2 pr-3 text-amber-300">{format!("{:?}", n.status)}</td>
                                            <td class="py-2 text-emerald-300">{format!("{}/{}", n.passed_checks_count, n.total_checks_count)}</td>
                                        </tr>
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    </div>
                </VoxelPanel>
            </main>
            <PortfolioFooter />
        </div>
    }
}
