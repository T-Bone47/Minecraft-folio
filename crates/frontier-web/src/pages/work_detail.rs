use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::voxel_ui::{IconArrowUpRight, IconBox, IconChevronRight};
use crate::pages::not_found::NotFoundPage;
use crate::pages::{evidence_level_str, evidence_tone_class, metric_evidence_level, status_label};
use frontier_data::PROJECTS;
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

#[component]
pub fn WorkDetailPage() -> impl IntoView {
    let params = use_params_map();

    move || {
        let slug = params.get().get("slug").unwrap_or_default();
        let Some(current_idx) = PROJECTS.iter().position(|p| p.slug == slug) else {
            return view! { <NotFoundPage /> }.into_any();
        };

        let project = &PROJECTS[current_idx];
        let prev_project = if current_idx > 0 {
            Some(&PROJECTS[current_idx - 1])
        } else {
            None
        };
        let next_project = if current_idx + 1 < PROJECTS.len() {
            Some(&PROJECTS[current_idx + 1])
        } else {
            None
        };
        let decisions = project.engineering_decisions.clone().unwrap_or_default();
        let pipeline = project.architecture.pipeline.clone().unwrap_or_default();
        let metrics = project.metrics.clone().unwrap_or_default();

        view! {
            <div class="technical-grid-bg min-h-screen flex flex-col text-[#f4f4f5] font-sans selection:bg-[#ff8000] selection:text-black">
                <PortfolioNav />

                <div class="bg-[#18181c] border-b-2 border-[#101012] px-3 sm:px-4 py-1.5 font-mono text-[10px] text-zinc-400 flex flex-wrap items-center justify-between gap-2 shadow-inner">
                    <div class="flex items-center gap-2">
                        <span class="w-2 h-2 bg-emerald-400 border border-emerald-200 shadow-[0_0_6px_#34d399] shrink-0" aria-hidden="true"></span>
                        <span class="font-pixel text-[9px] text-white mc-text-shadow">
                            {format!("FACILITY MANUAL: {}", project.facility.to_uppercase())}
                        </span>
                        <span class="text-zinc-600">"|"</span>
                        <span class="text-zinc-300">"10-CHAPTER ENGINEERING BLUEPRINT"</span>
                    </div>
                    <a href="/world" class="font-pixel text-[9px] text-yellow-400 hover:text-white mc-text-shadow flex items-center gap-1">
                        <span>"LOCATE IN 3D WORLD"</span>
                        <IconChevronRight class="w-3 h-3" />
                    </a>
                </div>

                <main id="main-content" class="flex-1 max-w-5xl w-full mx-auto px-4 sm:px-6 py-10 sm:py-16 space-y-12">
                    <div class="flex flex-wrap items-center justify-between gap-3 font-mono text-xs">
                        <a href="/work" class="mc-btn-stone px-3 py-2 text-[10px] flex items-center gap-1.5 text-zinc-300 hover:text-white">
                            <span>"< ALL CANONICAL SYSTEMS"</span>
                        </a>
                        <div class="flex flex-wrap items-center gap-2">
                            <a href="/roleforge" class="mc-btn-stone px-3 py-2 text-[10px] text-cyan-300 hover:text-white">
                                "ROLEFORGE"
                            </a>
                            <a href="/observatory" class="mc-btn-stone px-3 py-2 text-[10px] text-emerald-300 hover:text-white">
                                "OBSERVATORY"
                            </a>
                            <a href="/world" class="mc-btn-gold px-3.5 py-2 text-[10px] flex items-center gap-2">
                                <IconBox class="w-3.5 h-3.5" />
                                <span>"INSPECT FACILITY IN 3D WORLD"</span>
                            </a>
                        </div>
                    </div>

                    {project.evidence_review.clone().map(|rev| {
                        view! {
                            <aside class="border-l-4 border-amber-400 bg-zinc-900 p-4 text-sm text-zinc-300 font-mono space-y-1">
                                <strong>{format!("{} · {}", rev.status, rev.checked_at)}</strong>
                                <p>{rev.summary}</p>
                                <p class="text-xs text-zinc-400">
                                    "Detailed legacy narrative below is author-reported. The campus demonstrations are separate, explicitly synthetic teaching examples."
                                </p>
                            </aside>
                        }
                    })}

                    <header class="mc-sign p-6 sm:p-8 space-y-4 shadow-[0_6px_0_#000000]">
                        <div class="flex flex-wrap items-center gap-2 text-[10px] font-pixel text-yellow-300 mc-text-shadow-gold uppercase">
                            <span>{format!("FACILITY: {}", project.facility)}</span>
                            <span class="text-amber-600">"•"</span>
                            <span class="text-emerald-300">{status_label(project.status)}</span>
                            <span class="text-amber-600">"•"</span>
                            <span>{format!("YEAR: {}", project.year)}</span>
                        </div>

                        <h1 class="font-pixel text-2xl sm:text-4xl md:text-5xl text-white mc-text-shadow uppercase tracking-wide leading-tight">
                            {project.title.clone()}
                        </h1>

                        {project.is_game.unwrap_or(false).then(|| {
                            view! {
                                <div class="text-[10px] font-pixel text-amber-300 bg-amber-950/90 px-3 py-1 border-2 border-amber-600 mc-text-shadow inline-block">
                                    "[GAME — IN DEVELOPMENT] F1 STRATEGY & TEAM MANAGEMENT"
                                </div>
                            }
                        })}

                        <div class="font-pixel text-xs sm:text-sm text-yellow-300 mc-text-shadow-gold">
                            {project.tagline.clone()}
                        </div>

                        <p class="text-xs sm:text-sm text-[#f5eedc] font-mono leading-relaxed max-w-3xl">
                            {project.description.clone()}
                        </p>

                        <div class="flex flex-wrap gap-1.5 pt-2 border-t border-amber-800/60">
                            {project
                                .technologies
                                .iter()
                                .map(|tech| {
                                    view! {
                                        <span class="mc-item-chip px-2.5 py-1 text-[10px] text-amber-100 font-mono">
                                            {tech.clone()}
                                        </span>
                                    }
                                })
                                .collect_view()}
                        </div>

                        <div class="flex flex-wrap gap-2 pt-2">
                            {project.links.demo.clone().map(|url| {
                                view! {
                                    <a href=url target="_blank" rel="noopener noreferrer" class="mc-btn-gold px-3.5 py-2 text-[10px] flex items-center gap-2">
                                        <span>"LIVE DEMO"</span>
                                        <IconArrowUpRight class="w-3.5 h-3.5" />
                                    </a>
                                }
                            })}
                            {project.links.repository.clone().map(|url| {
                                view! {
                                    <a href=url target="_blank" rel="noopener noreferrer" class="mc-btn-stone px-3.5 py-2 text-[10px] flex items-center gap-2 text-zinc-200 hover:text-white">
                                        <span>"SOURCE CODE"</span>
                                        <IconArrowUpRight class="w-3.5 h-3.5" />
                                    </a>
                                }
                            })}
                            <a href=format!("/multiverse/{}", project.slug) class="mc-btn-stone px-3.5 py-2 text-[10px] text-sky-300 hover:text-white">
                                "MULTIVERSE VIEW"
                            </a>
                            <a href="/proofcast" class="mc-btn-stone px-3.5 py-2 text-[10px] text-emerald-300 hover:text-white">
                                "PROOFCAST"
                            </a>
                        </div>
                    </header>

                    <div class="space-y-8 font-mono">
                        <section class="mc-gui-box p-6 space-y-3 hover:border-[#ff8000] transition-colors">
                            <div class="flex items-center gap-2 border-b-2 border-[#121214] pb-2.5">
                                <span class="mc-btn-gold px-2 py-0.5 text-[9px]">"01"</span>
                                <h2 class="font-pixel text-xs text-white mc-text-shadow uppercase">
                                    "PROBLEM STATEMENT & ENGINEERING CONSTRAINTS"
                                </h2>
                            </div>
                            <div class="mc-slot-box p-4 text-xs sm:text-sm text-zinc-300 leading-relaxed border-l-4 border-l-[#ff8000]">
                                {project.problem_statement.clone()}
                            </div>
                        </section>

                        <section class="mc-gui-box p-6 space-y-3 hover:border-sky-500 transition-colors">
                            <div class="flex items-center gap-2 border-b-2 border-[#121214] pb-2.5">
                                <span class="mc-btn-stone px-2 py-0.5 text-[9px] text-sky-300">"02"</span>
                                <h2 class="font-pixel text-xs text-white mc-text-shadow uppercase">
                                    "SYSTEM SPECIFICATION & ARCHITECTURAL SCOPE"
                                </h2>
                            </div>
                            <div class="mc-slot-box p-4 text-xs sm:text-sm text-zinc-300 leading-relaxed border-l-4 border-l-sky-500">
                                {project.system_overview.clone()}
                            </div>
                        </section>

                        <section class="mc-gui-box p-6 space-y-4 hover:border-yellow-500 transition-colors">
                            <div class="flex items-center gap-2 border-b-2 border-[#121214] pb-2.5">
                                <span class="mc-btn-gold px-2 py-0.5 text-[9px]">"03"</span>
                                <h2 class="font-pixel text-xs text-white mc-text-shadow uppercase">
                                    "DATA ARCHITECTURE & REASONING PIPELINE"
                                </h2>
                            </div>
                            <p class="mc-slot-box p-3.5 text-xs sm:text-sm text-zinc-300 leading-relaxed">
                                {project.architecture.summary.clone()}
                            </p>
                            {(!pipeline.is_empty()).then(|| {
                                view! {
                                    <div class="space-y-2 pt-1">
                                        <div class="font-pixel text-[9px] text-yellow-400 mc-text-shadow uppercase">
                                            "PIPELINE STAGES FLOW:"
                                        </div>
                                        {pipeline
                                            .into_iter()
                                            .enumerate()
                                            .map(|(i, stage)| {
                                                let kids = stage.children.unwrap_or_default();
                                                view! {
                                                    <div class="mc-slot-box p-3 space-y-1.5">
                                                        <div class="font-pixel text-[10px] text-white mc-text-shadow">
                                                            {format!("STAGE 0{}: {}", i + 1, stage.label.to_uppercase())}
                                                        </div>
                                                        {(!kids.is_empty()).then(|| {
                                                            view! {
                                                                <div class="flex flex-wrap gap-1.5 pl-4 pt-1">
                                                                    {kids
                                                                        .into_iter()
                                                                        .map(|c| {
                                                                            view! {
                                                                                <span class="mc-item-chip text-[10px] px-2 py-0.5 text-zinc-300">{c}</span>
                                                                            }
                                                                        })
                                                                        .collect_view()}
                                                                </div>
                                                            }
                                                        })}
                                                    </div>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                }
                            })}
                        </section>

                        <section class="mc-gui-box p-6 space-y-3 hover:border-emerald-500 transition-colors">
                            <div class="flex items-center gap-2 border-b-2 border-[#121214] pb-2.5">
                                <span class="mc-btn-emerald px-2 py-0.5 text-[9px]">"04"</span>
                                <h2 class="font-pixel text-xs text-white mc-text-shadow uppercase">
                                    "ENGINEERING APPROACH & FORMULATION"
                                </h2>
                            </div>
                            <div class="mc-slot-box p-4 text-xs sm:text-sm text-zinc-300 leading-relaxed border-l-4 border-l-emerald-500">
                                {project.engineering_approach.clone()}
                            </div>
                        </section>

                        <section class="mc-gui-box p-6 space-y-4 hover:border-purple-500 transition-colors">
                            <div class="flex items-center gap-2 border-b-2 border-[#121214] pb-2.5">
                                <span class="mc-btn-stone px-2 py-0.5 text-[9px] text-purple-300">"05"</span>
                                <h2 class="font-pixel text-xs text-white mc-text-shadow uppercase">
                                    "IMPLEMENTATION & DECISION RATIONALE"
                                </h2>
                            </div>
                            <p class="mc-slot-box p-4 text-xs sm:text-sm text-zinc-300 leading-relaxed">
                                {project.implementation_details.clone()}
                            </p>
                            {(!decisions.is_empty()).then(|| {
                                view! {
                                    <div class="space-y-2 pt-1">
                                        <div class="font-pixel text-[9px] text-purple-300 mc-text-shadow uppercase">
                                            "RECORDED ARCHITECTURAL GUARANTEES:"
                                        </div>
                                        {decisions
                                            .into_iter()
                                            .map(|d| {
                                                view! {
                                                    <div class="mc-slot-box p-3 space-y-1">
                                                        <h3 class="font-pixel text-[10px] text-white mc-text-shadow">{d.title}</h3>
                                                        <p class="text-xs text-zinc-400 leading-relaxed">{d.rationale}</p>
                                                    </div>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                }
                            })}
                        </section>

                        <section class="mc-gui-box p-6 space-y-3 hover:border-cyan-500 transition-colors">
                            <div class="flex items-center gap-2 border-b-2 border-[#121214] pb-2.5">
                                <span class="mc-btn-cyan px-2 py-0.5 text-[9px]">"06"</span>
                                <h2 class="font-pixel text-xs text-white mc-text-shadow uppercase">
                                    "VALIDATION & TESTING METHODOLOGY"
                                </h2>
                            </div>
                            <div class="mc-slot-box p-4 text-xs sm:text-sm text-zinc-300 leading-relaxed border-l-4 border-l-cyan-500">
                                {project.validation_strategy.clone()}
                            </div>
                        </section>

                        <section class="mc-gui-box p-6 space-y-4 hover:border-emerald-400 transition-colors">
                            <div class="flex items-center gap-2 border-b-2 border-[#121214] pb-2.5">
                                <span class="mc-btn-emerald px-2 py-0.5 text-[9px]">"07"</span>
                                <h2 class="font-pixel text-xs text-white mc-text-shadow uppercase">
                                    "RESULTS & VERIFIED NUMERICAL EVIDENCE"
                                </h2>
                            </div>
                            <p class="mc-slot-box p-4 text-xs sm:text-sm text-zinc-300 leading-relaxed">
                                {project.results_and_evidence.clone()}
                            </p>
                            {(!metrics.is_empty()).then(|| {
                                view! {
                                    <div class="grid grid-cols-2 sm:grid-cols-4 gap-2.5">
                                        {metrics
                                            .into_iter()
                                            .map(|m| {
                                                let grade = metric_evidence_level(&m);
                                                let grade_cls = format!(
                                                    "inline-block mt-1 font-pixel text-[7px] px-1 border {}",
                                                    evidence_tone_class(grade)
                                                );
                                                view! {
                                                    <div class="mc-slot-box p-3 flex flex-col justify-between">
                                                        <div class="font-pixel text-sm sm:text-base text-yellow-400 mc-text-shadow">{m.value}</div>
                                                        <div class="font-pixel text-[8px] text-zinc-400 uppercase mt-1">{m.label}</div>
                                                        <span class=grade_cls>{evidence_level_str(grade).to_uppercase()}</span>
                                                    </div>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                }
                            })}
                            {project.illustrative_label.clone().map(|lbl| {
                                view! {
                                    <div class="mc-slot-box p-2.5 text-[10px] text-amber-300 border-amber-800/60">
                                        "NOTE: Dynamic traces in client demonstrations are designated as: "
                                        <strong>{lbl}</strong>
                                    </div>
                                }
                            })}
                        </section>

                        <section class="mc-obsidian-box p-6 space-y-3 border-red-900/60 hover:border-red-600 transition-colors">
                            <div class="flex items-center gap-2 border-b-2 border-[#140f1a] pb-2.5">
                                <span class="mc-btn-stone px-2 py-0.5 text-[9px] text-red-400 !border-red-700">"08"</span>
                                <h2 class="font-pixel text-xs text-red-300 mc-text-shadow uppercase">
                                    "KNOWN LIMITATIONS & BOUNDARY CONDITIONS"
                                </h2>
                            </div>
                            <div class="mc-slot-box p-4 text-xs sm:text-sm text-zinc-300 leading-relaxed border-l-4 border-l-red-500">
                                {project.limitations.clone()}
                            </div>
                        </section>

                        <section class="mc-sign p-6 space-y-3 shadow-[0_4px_0_#000000]">
                            <div class="flex items-center gap-2 border-b border-amber-800 pb-2.5">
                                <span class="mc-btn-gold px-2 py-0.5 text-[9px]">"09"</span>
                                <h2 class="font-pixel text-xs text-yellow-300 mc-text-shadow-gold uppercase">
                                    "WHAT I LEARNED // PROBLEM -> FAILURE MODE -> ANALYSIS -> FIX"
                                </h2>
                            </div>
                            <div class="mc-slot-box p-4 text-xs sm:text-sm text-[#f5eedc] leading-relaxed border-l-4 border-l-amber-500">
                                {project.what_i_learned.clone()}
                            </div>
                        </section>

                        <section class="mc-gui-box p-6 space-y-3 hover:border-sky-400 transition-colors">
                            <div class="flex items-center gap-2 border-b-2 border-[#121214] pb-2.5">
                                <span class="mc-btn-stone px-2 py-0.5 text-[9px] text-sky-400">"10"</span>
                                <h2 class="font-pixel text-xs text-white mc-text-shadow uppercase">
                                    "NEXT ITERATION & ROADMAP"
                                </h2>
                            </div>
                            <div class="mc-slot-box p-4 text-xs sm:text-sm text-zinc-300 leading-relaxed border-l-4 border-l-sky-400">
                                {project.next_iteration.clone()}
                            </div>
                        </section>
                    </div>

                    <div class="mt-16 pt-8 border-t-2 border-[#121214] font-mono text-xs flex flex-col sm:flex-row items-center justify-between gap-4">
                        {match prev_project {
                            Some(prev) => view! {
                                <a href=format!("/work/{}", prev.slug) class="mc-btn-stone px-3 py-2 text-[10px] flex items-center gap-1.5">
                                    <span>{format!("< PREV: {}", prev.short_title)}</span>
                                </a>
                            }.into_any(),
                            None => view! { <div></div> }.into_any(),
                        }}

                        <a href="/world" class="mc-btn-gold px-4 py-2.5 text-xs flex items-center gap-2">
                            <IconBox class="w-4 h-4" />
                            <span>"RETURN TO 3D WORLD"</span>
                        </a>

                        {match next_project {
                            Some(next) => view! {
                                <a href=format!("/work/{}", next.slug) class="mc-btn-stone px-3 py-2 text-[10px] flex items-center gap-1.5">
                                    <span>{format!("NEXT: {} >", next.short_title)}</span>
                                </a>
                            }.into_any(),
                            None => view! { <div></div> }.into_any(),
                        }}
                    </div>
                </main>

                <PortfolioFooter />
            </div>
        }
        .into_any()
    }
}
