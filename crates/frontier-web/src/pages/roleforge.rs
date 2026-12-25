use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelLampTone, VoxelPanel, VoxelPanelMaterial,
};
use crate::pages::download_text_file;
use frontier_core::roleforge::{
    EvidenceMatchResult, EvidenceMatchSummary, RequirementPriority, RoleRequirement,
    VisitorTimeBudget, add_custom_requirement, canonical_skill_taxonomy, compile_mission,
    compile_mission_v2, create_requirements_from_parsed_candidates,
    create_requirements_from_preset, curated_role_presets, engineering_evidence_graph,
    generate_evidence_brief, match_requirements_to_evidence, parse_job_description,
    remove_requirement, sanitize_job_description_text, summarize_evidence_matches,
    update_requirement_importance, update_requirement_priority,
};
use leptos::prelude::*;

pub struct JdPreview {
    pub sanitized_text: String,
    pub requirements: Vec<RoleRequirement>,
    pub matches: Vec<EvidenceMatchResult>,
    pub summary: EvidenceMatchSummary,
}

/// Deterministic client-side JD compiler: strips `<script>` & HTML, honours negation,
/// and maps recognised skills directly to verified evidence nodes without fake ATS percentages.
pub fn compile_jd_preview(raw: &str) -> JdPreview {
    let sanitized_text = sanitize_job_description_text(raw);
    let parsed = parse_job_description(&sanitized_text);
    let requirements = create_requirements_from_parsed_candidates(&parsed);
    let matches = match_requirements_to_evidence(&requirements, engineering_evidence_graph());
    let summary = summarize_evidence_matches(&matches);
    JdPreview {
        sanitized_text,
        requirements,
        matches,
        summary,
    }
}

fn parse_priority(s: &str) -> RequirementPriority {
    match s {
        "REQUIRED" => RequirementPriority::Required,
        "PREFERRED" => RequirementPriority::Preferred,
        "OPTIONAL" => RequirementPriority::Optional,
        _ => RequirementPriority::Unclear,
    }
}

fn parse_budget(s: &str) -> VisitorTimeBudget {
    match s {
        "QUICK_90S" => VisitorTimeBudget::Quick90s,
        "DEEP_DIVE" => VisitorTimeBudget::DeepDive,
        _ => VisitorTimeBudget::Professional5m,
    }
}

#[component]
pub fn RoleForgePage() -> impl IntoView {
    let presets = curated_role_presets();
    let default_jd = String::from(
        "Required: Python, TypeScript, FastAPI, real-time telemetry pipelines, and automated testing. Preferred: TimescaleDB, Docker.",
    );
    let jd_input = RwSignal::new(default_jd.clone());
    let init_preview = compile_jd_preview(&default_jd);
    let sanitized_preview = RwSignal::new(init_preview.sanitized_text);
    let requirements = RwSignal::new(init_preview.requirements);
    let budget = RwSignal::new(VisitorTimeBudget::Professional5m);
    let custom_skill_id = RwSignal::new(String::from("lang-python"));

    let matches = Memo::new(move |_| {
        match_requirements_to_evidence(&requirements.get(), engineering_evidence_graph())
    });
    let summary = Memo::new(move |_| summarize_evidence_matches(&matches.get()));
    let mission_v2 = Memo::new(move |_| {
        compile_mission_v2(
            "Custom Role Specification",
            "custom-role",
            &requirements.get(),
            budget.get(),
            None,
            None,
        )
    });

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="COMPILER: READY"
                location="ROLEFORGE PROOF COMPILER"
                badge_text="ZERO FAKE ATS"
                badge_label="VERIFIED COMMITS"
                badge_href="/roleforge/defense"
            />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap items-center gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Cyan>"PROOF COMPILER // ROLEFORGE"</VoxelBadge>
                        <VoxelBadge tone=VoxelBadgeTone::Emerald>"CLIENT-SIDE PRIVACY"</VoxelBadge>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">
                        "ROLEFORGE WORKBENCH"
                    </h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300 max-w-3xl bg-black/40 p-3 border-l-2 border-cyan-400">
                        "Paste a technical job description or pick a preset. RoleForge strips script tags, honours negations, categorizes evidence into DIRECT / RELATED / PARTIAL / NONE (never fake ATS scores), and compiles an optimal Mission V2 walkthrough."
                    </p>
                    <div class="flex flex-wrap gap-2">
                        <a href="/roleforge/defense" class="voxel-btn voxel-btn-red px-3 py-1.5 text-[10px] font-pixel">"DEFENSE ARENA"</a>
                        <a href="/roleforge/passport" class="voxel-btn voxel-btn-cyan px-3 py-1.5 text-[10px] font-pixel">"EVIDENCE PASSPORT"</a>
                        <a href="/roleforge/review" class="voxel-btn px-3 py-1.5 text-[10px] font-pixel">"REVIEW BOARD"</a>
                        <a href="/roleforge/mission/default" class="voxel-btn voxel-btn-gold px-3 py-1.5 text-[10px] font-pixel">"MISSION VIEW"</a>
                    </div>
                </header>

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 min-w-0">
                    <VoxelPanel
                        material=VoxelPanelMaterial::Deepslate
                        title="JOB DESCRIPTION PARSER"
                        title_lamp=VoxelLampTone::Cyan
                        class="lg:col-span-5 min-w-0"
                    >
                        <div class="space-y-4 font-mono text-xs">
                            <h2 class="font-pixel text-[10px] text-white uppercase">"Input Specification"</h2>
                            <textarea
                                rows="6"
                                data-testid="roleforge-jd-input"
                                aria-label="Job description input"
                                class="w-full bg-[#0b0d12] border border-[#3f4756] p-2.5 text-zinc-200 text-xs"
                                prop:value=move || jd_input.get()
                                on:input=move |ev| { let _ = jd_input.try_set(event_target_value(&ev)); }
                            ></textarea>
                            <div class="flex flex-wrap gap-2">
                                <button
                                    type="button"
                                    data-testid="roleforge-compile-btn"
                                    on:click=move |_| {
                                        let preview = compile_jd_preview(&jd_input.get_untracked());
                                        let _ = sanitized_preview.try_set(preview.sanitized_text);
                                        let _ = requirements.try_set(preview.requirements);
                                    }
                                    class="voxel-btn voxel-btn-gold px-4 py-2 text-[10px] font-pixel"
                                >
                                    "PARSE & COMPILE MISSION"
                                </button>
                                <select
                                    aria-label="Time budget"
                                    class="bg-[#101216] border border-[#3f4756] px-2 py-1.5 text-zinc-100"
                                    prop:value=move || budget.get().as_str()
                                    on:change=move |ev| { let _ = budget.try_set(parse_budget(&event_target_value(&ev))); }
                                >
                                    <option value="QUICK_90S">"90s Quick Pass"</option>
                                    <option value="PROFESSIONAL_5M">"5m Deep Dive"</option>
                                    <option value="DEEP_DIVE">"10m Full Audit"</option>
                                </select>
                            </div>
                            <div class="p-2 bg-[#0b0d12] border border-[#2d333d] text-[10px] text-zinc-400">
                                <span class="text-cyan-300 font-bold">"Sanitized text: "</span>
                                <span data-testid="roleforge-sanitized-preview">{move || sanitized_preview.get()}</span>
                            </div>

                            <div class="space-y-2 border-t border-[#2d333d] pt-3">
                                <h3 class="font-pixel text-[10px] text-amber-300 uppercase">"Add Custom Skill"</h3>
                                <div class="flex gap-2">
                                    <select
                                        aria-label="Custom skill"
                                        class="flex-1 min-w-0 bg-[#101216] border border-[#3f4756] p-1.5 text-zinc-100"
                                        prop:value=move || custom_skill_id.get()
                                        on:change=move |ev| { let _ = custom_skill_id.try_set(event_target_value(&ev)); }
                                    >
                                        {canonical_skill_taxonomy().iter().map(|s| view! {
                                            <option value=s.id.clone()>{s.name.clone()}</option>
                                        }).collect_view()}
                                    </select>
                                    <button
                                        type="button"
                                        on:click=move |_| {
                                            let sid = custom_skill_id.get_untracked();
                                            let _ = requirements.try_update(|reqs| {
                                                *reqs = add_custom_requirement(reqs, &sid, RequirementPriority::Required, 3);
                                            });
                                        }
                                        class="voxel-btn px-3 py-1.5 text-[10px] font-pixel shrink-0"
                                    >
                                        "ADD"
                                    </button>
                                </div>
                            </div>

                            <div class="space-y-2 border-t border-[#2d333d] pt-3">
                                <h3 class="font-pixel text-[10px] text-emerald-300 uppercase">"Curated Role Presets"</h3>
                                <div class="flex flex-wrap gap-1.5">
                                    {presets.iter().map(|p| {
                                        let preset = p.clone();
                                        let title = p.short_title.clone();
                                        view! {
                                            <button
                                                type="button"
                                                on:click=move |_| {
                                                    let _ = requirements.try_set(create_requirements_from_preset(&preset));
                                                }
                                                class="px-2 py-1 border border-[#3f4756] bg-[#121418] hover:border-amber-400 text-[10px] text-zinc-200"
                                            >
                                                {title}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        </div>
                    </VoxelPanel>

                    <div class="lg:col-span-7 space-y-5 min-w-0">
                        <VoxelPanel
                            material=VoxelPanelMaterial::Carbon
                            title="REQUIREMENTS & EVIDENCE GRAPH"
                            title_lamp=VoxelLampTone::Emerald
                        >
                            {move || {
                                let sum = summary.get();
                                let mlist = matches.get();
                                view! {
                                    <div class="space-y-4 font-mono">
                                        <div class="grid grid-cols-2 sm:grid-cols-4 gap-2 text-xs">
                                            <div class="p-2 bg-[#121418] border border-emerald-500/40">
                                                <div class="text-[9px] text-zinc-400">"DIRECT"</div>
                                                <div class="font-pixel text-sm text-emerald-300">{sum.direct_count}</div>
                                            </div>
                                            <div class="p-2 bg-[#121418] border border-cyan-500/40">
                                                <div class="text-[9px] text-zinc-400">"RELATED"</div>
                                                <div class="font-pixel text-sm text-cyan-300">{sum.related_count}</div>
                                            </div>
                                            <div class="p-2 bg-[#121418] border border-amber-500/40">
                                                <div class="text-[9px] text-zinc-400">"PARTIAL"</div>
                                                <div class="font-pixel text-sm text-amber-300">{sum.partial_count}</div>
                                            </div>
                                            <div class="p-2 bg-[#121418] border border-[#3f4756]">
                                                <div class="text-[9px] text-zinc-400">"NONE / GAP"</div>
                                                <div class="font-pixel text-sm text-zinc-300">{sum.none_count}</div>
                                            </div>
                                        </div>

                                        <h2 class="font-pixel text-[10px] text-white uppercase">"Editable Requirement Matrix"</h2>
                                        <div class="overflow-x-auto max-w-full">
                                            <table class="w-full min-w-[540px] text-left text-xs border-collapse">
                                                <thead>
                                                    <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px] uppercase">
                                                        <th class="py-2 pr-2">"Skill"</th>
                                                        <th class="py-2 pr-2">"Priority"</th>
                                                        <th class="py-2 pr-2">"Wt"</th>
                                                        <th class="py-2 pr-2">"Strength"</th>
                                                        <th class="py-2">"Action"</th>
                                                    </tr>
                                                </thead>
                                                <tbody>
                                                    {mlist.into_iter().map(|res| {
                                                        let req_id = res.requirement.id.clone();
                                                        let req_id_imp = res.requirement.id.clone();
                                                        let req_id_rm = res.requirement.id.clone();
                                                        let cur_p = res.requirement.priority.as_str().to_string();
                                                        let cur_imp = res.requirement.importance;
                                                        view! {
                                                            <tr class="border-b border-[#222730]">
                                                                <td class="py-2 pr-2 text-zinc-100">{res.requirement.skill_name}</td>
                                                                <td class="py-2 pr-2">
                                                                    <select
                                                                        aria-label="Requirement priority"
                                                                        class="bg-[#101216] border border-[#3f4756] p-1 text-[10px] text-zinc-100"
                                                                        prop:value=cur_p
                                                                        on:change=move |ev| {
                                                                            let p = parse_priority(&event_target_value(&ev));
                                                                            let _ = requirements.try_update(|reqs| *reqs = update_requirement_priority(reqs, &req_id, p));
                                                                        }
                                                                    >
                                                                        <option value="REQUIRED">"REQUIRED"</option>
                                                                        <option value="PREFERRED">"PREFERRED"</option>
                                                                        <option value="OPTIONAL">"OPTIONAL"</option>
                                                                    </select>
                                                                </td>
                                                                <td class="py-2 pr-2">
                                                                    <select
                                                                        aria-label="Requirement importance"
                                                                        class="bg-[#101216] border border-[#3f4756] p-1 text-[10px] text-zinc-100"
                                                                        prop:value=cur_imp.to_string()
                                                                        on:change=move |ev| {
                                                                            if let Ok(v) = event_target_value(&ev).parse::<u32>() {
                                                                                let _ = requirements.try_update(|reqs| *reqs = update_requirement_importance(reqs, &req_id_imp, v));
                                                                            }
                                                                        }
                                                                    >
                                                                        <option value="1">"1"</option>
                                                                        <option value="2">"2"</option>
                                                                        <option value="3">"3"</option>
                                                                        <option value="4">"4"</option>
                                                                        <option value="5">"5"</option>
                                                                    </select>
                                                                </td>
                                                                <td class="py-2 pr-2 text-cyan-300 text-[10px]">{format!("{:?}", res.strength)}</td>
                                                                <td class="py-2">
                                                                    <button
                                                                        type="button"
                                                                        on:click=move |_| {
                                                                            let _ = requirements.try_update(|reqs| *reqs = remove_requirement(reqs, &req_id_rm));
                                                                        }
                                                                        class="text-red-400 hover:text-red-200 underline text-[10px]"
                                                                    >
                                                                        "Drop"
                                                                    </button>
                                                                </td>
                                                            </tr>
                                                        }
                                                    }).collect_view()}
                                                </tbody>
                                            </table>
                                        </div>
                                    </div>
                                }
                            }}
                        </VoxelPanel>

                        <VoxelPanel
                            material=VoxelPanelMaterial::Deepslate
                            title="MISSION OPTIMIZER V2 & BRIEF EXPORT"
                            title_lamp=VoxelLampTone::Amber
                        >
                            {move || {
                                let m = mission_v2.get();
                                view! {
                                    <div class="space-y-3 font-mono text-xs">
                                        <div class="flex flex-wrap items-center justify-between gap-2">
                                            <h2 class="font-pixel text-[10px] text-amber-300 uppercase">
                                                {format!("Solver: {:?} · {}s / {}s", m.optimization_audit.solver_used, m.total_duration_seconds, m.optimization_audit.budget_seconds)}
                                            </h2>
                                            <button
                                                type="button"
                                                on:click=move |_| {
                                                    let m1 = compile_mission("Custom Role", "custom-role", &requirements.get_untracked(), budget.get_untracked(), None);
                                                    let brief = generate_evidence_brief(&m1, Some("Custom Role"));
                                                    if let Ok(json_str) = serde_json::to_string_pretty(&brief) {
                                                        download_text_file("roleforge-evidence-brief.json", "application/json", &json_str);
                                                    }
                                                }
                                                class="voxel-btn voxel-btn-cyan px-3 py-1.5 text-[10px] font-pixel"
                                            >
                                                "EXPORT BRIEF JSON"
                                            </button>
                                        </div>
                                        <div class="space-y-2">
                                            {m.steps.into_iter().map(|step| view! {
                                                <div class="p-2.5 bg-[#121418] border border-[#2d333d] flex flex-wrap justify-between gap-2">
                                                    <div>
                                                        <div class="font-pixel text-[10px] text-white">{format!("{}. {}", step.step_index + 1, step.title)}</div>
                                                        <div class="text-[11px] text-zinc-400">{step.role_explanation}</div>
                                                    </div>
                                                    <span class="text-cyan-300 shrink-0">{format!("{}s", step.estimated_duration_seconds)}</span>
                                                </div>
                                            }).collect_view()}
                                        </div>
                                    </div>
                                }
                            }}
                        </VoxelPanel>
                    </div>
                </div>

                <section class="space-y-3">
                    <h2 class="font-pixel text-xs text-amber-300 uppercase">"Curated Role Tracks"</h2>
                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
                        {presets.iter().map(|p| view! {
                            <a href=format!("/roleforge/role/{}", p.slug) class="p-4 border-2 border-[#3f4756] bg-[#16181e] hover:border-amber-400 space-y-2 min-w-0">
                                <h3 class="font-pixel text-[11px] text-white uppercase">{p.title.clone()}</h3>
                                <p class="font-mono text-xs text-zinc-400">{p.description.clone()}</p>
                            </a>
                        }).collect_view()}
                    </div>
                </section>
            </main>
            <PortfolioFooter />
        </div>
    }
}
