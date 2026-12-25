use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelLampTone, VoxelPanel, VoxelPanelMaterial,
};
use crate::pages::not_found::NotFoundPage;
use frontier_core::handoff::{
    DECISION_RECORDS, ENGINEERING_TASKS, FEEDBACK_RECORDS, OWNERSHIP_RECORDS, PROJECT_HANDOFFS,
    QUESTION_DELIVERY_NOTICE, REVIEW_CASES, ReviewCaseType, WALKTHROUGHS, build_technical_question,
    evaluate_feedback_publication, evaluate_ownership_publication,
    evaluate_review_case_publication, evaluate_walkthrough_publication, executable_capsules_for,
    get_handoff_registry_health, source_only_reactors_for, validate_question_input,
};
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

#[component]
fn HandoffNavBar(active: &'static str) -> impl IntoView {
    let links = [
        ("/handoff", "HUB"),
        ("/handoff/ownership", "OWNERSHIP"),
        ("/handoff/decisions", "DECISIONS"),
        ("/handoff/reviews", "REVIEWS"),
        ("/handoff/walkthroughs", "WALKTHROUGHS"),
        ("/handoff/tasks", "TASKS"),
        ("/handoff/feedback", "FEEDBACK"),
    ];
    view! {
        <nav aria-label="Handoff sections" class="flex flex-wrap gap-2">
            {links
                .into_iter()
                .map(|(href, label)| {
                    view! {
                        <a
                            href=href
                            class=if href == active {
                                "voxel-btn voxel-btn-gold px-3 py-1.5 text-[10px] font-pixel"
                            } else {
                                "voxel-btn px-3 py-1.5 text-[10px] font-pixel"
                            }
                        >
                            {label}
                        </a>
                    }
                })
                .collect_view()}
        </nav>
    }
}

#[component]
fn DraftQuestionBuilder(
    project_id: String,
    project_name: String,
    default_module: String,
    audited_commit: String,
) -> impl IntoView {
    let module_path = RwSignal::new(default_module);
    let visitor_name = RwSignal::new(String::new());
    let question_text = RwSignal::new(String::new());
    let built_mailto = RwSignal::new(None::<(String, String)>);
    let problems = RwSignal::new(Vec::<String>::new());

    view! {
        <VoxelPanel material=VoxelPanelMaterial::Deepslate title="TECHNICAL DISCUSSION DESK (LOCAL DRAFT)" title_lamp=VoxelLampTone::Cyan>
            <div class="space-y-3 font-mono text-xs min-w-0">
                <h2 class="font-pixel text-[11px] text-cyan-300 uppercase">"Draft Question Builder"</h2>
                <p class="text-[11px] text-zinc-400">{QUESTION_DELIVERY_NOTICE}</p>
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <label class="block space-y-1">
                        <span class="text-zinc-300">"Module Path"</span>
                        <input
                            type="text"
                            class="w-full bg-[#0b0d12] border border-[#3f4756] p-2 text-zinc-100"
                            prop:value=move || module_path.get()
                            on:input=move |ev| { let _ = module_path.try_set(event_target_value(&ev)); }
                        />
                    </label>
                    <label class="block space-y-1">
                        <span class="text-zinc-300">"Your Name (optional)"</span>
                        <input
                            type="text"
                            class="w-full bg-[#0b0d12] border border-[#3f4756] p-2 text-zinc-100"
                            prop:value=move || visitor_name.get()
                            on:input=move |ev| { let _ = visitor_name.try_set(event_target_value(&ev)); }
                        />
                    </label>
                </div>
                <label class="block space-y-1">
                    <span class="text-zinc-300">"Technical Question"</span>
                    <textarea
                        rows="3"
                        class="w-full bg-[#0b0d12] border border-[#3f4756] p-2 text-zinc-100"
                        placeholder="Ask about invariants, trade-offs, test coverage, or a specific commit..."
                        prop:value=move || question_text.get()
                        on:input=move |ev| { let _ = question_text.try_set(event_target_value(&ev)); }
                    ></textarea>
                </label>
                <button
                    type="button"
                    data-testid="handoff-build-draft-btn"
                    on:click=move |_| {
                        let mod_p = module_path.get_untracked();
                        let q = question_text.get_untracked();
                        let vname = visitor_name.get_untracked();
                        let check = validate_question_input(&project_id, &mod_p, &audited_commit, &q);
                        if !check.ok {
                            let _ = problems.try_set(check.problems);
                            let _ = built_mailto.try_set(None);
                            return;
                        }
                        let draft = build_technical_question(
                            &project_name,
                            &mod_p,
                            &audited_commit,
                            None,
                            None,
                            (!vname.trim().is_empty()).then_some(vname.as_str()),
                            &q,
                        );
                        let _ = problems.try_set(Vec::new());
                        let _ = built_mailto.try_set(Some((draft.subject, draft.mailto_href)));
                    }
                    class="voxel-btn voxel-btn-cyan px-4 py-2 text-[10px] font-pixel"
                >
                    "PREPARE LOCAL MAIL DRAFT"
                </button>
                {move || {
                    let probs = problems.get();
                    (!probs.is_empty()).then(|| view! {
                        <div class="p-2.5 border border-red-500/50 bg-red-950/20 text-red-200 space-y-1">
                            {probs.into_iter().map(|p| view! { <div>{p}</div> }).collect_view()}
                        </div>
                    })
                }}
                {move || built_mailto.get().map(|(subj, href)| view! {
                    <div class="p-3 border border-emerald-500/50 bg-emerald-950/20 space-y-2" data-testid="handoff-draft-ready">
                        <div class="text-emerald-300 font-bold">{format!("Draft prepared: {subj}")}</div>
                        <a href=href class="voxel-btn voxel-btn-emerald px-3 py-1.5 text-[10px] font-pixel inline-block">
                            "OPEN IN MAIL CLIENT"
                        </a>
                    </div>
                })}
            </div>
        </VoxelPanel>
    }
}

#[component]
pub fn HandoffHubPage() -> impl IntoView {
    let health = get_handoff_registry_health();
    let first_proj = PROJECT_HANDOFFS.first();

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="HANDOFF: VERIFIED"
                location="ENGINEERING HANDOVER HUB"
                badge_text="WITHHELD HONEST"
                badge_label=format!("{} WITHHELD", health.ownership_withheld)
                badge_href="/handoff/ownership"
            />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <VoxelBadge tone=VoxelBadgeTone::Gold>"FRONTIER HANDOFF // WORK WITH ME"</VoxelBadge>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">
                        "WORK WITH ME BEFORE YOU HIRE ME"
                    </h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300 max-w-3xl bg-black/40 p-3 border-l-2 border-amber-400">
                        "Commit-pinned engineering handovers for RaceMind AI, Sentinel AI, and EA FC Intelligence. Personal ownership claims remain WITHHELD until authored and approved — gaps are stated directly instead of filled with invented narratives."
                    </p>
                    <HandoffNavBar active="/handoff" />
                </header>

                <div class="grid grid-cols-2 sm:grid-cols-4 gap-3 font-mono">
                    <div class="p-3 bg-[#121418] border border-[#2d333d]">
                        <div class="text-[9px] text-zinc-400">"PROJECTS"</div>
                        <div class="font-pixel text-lg text-cyan-300 mt-1">{health.projects}</div>
                    </div>
                    <div class="p-3 bg-[#121418] border border-amber-500/40">
                        <div class="text-[9px] text-zinc-400">"CLAIMS WITHHELD"</div>
                        <div class="font-pixel text-lg text-amber-300 mt-1">{health.ownership_withheld}</div>
                    </div>
                    <div class="p-3 bg-[#121418] border border-[#2d333d]">
                        <div class="text-[9px] text-zinc-400">"DECISIONS / REVIEWS"</div>
                        <div class="font-pixel text-lg text-emerald-300 mt-1">{format!("{} / {}", health.decisions, health.review_cases)}</div>
                    </div>
                    <div class="p-3 bg-[#121418] border border-[#2d333d]">
                        <div class="text-[9px] text-zinc-400">"WORK ORDERS"</div>
                        <div class="font-pixel text-lg text-white mt-1">{health.proposed_tasks}</div>
                    </div>
                </div>

                <section class="space-y-3">
                    <h2 class="font-pixel text-xs text-amber-300 uppercase">"Project Handover Packs"</h2>
                    <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
                        {PROJECT_HANDOFFS
                            .iter()
                            .map(|proj| {
                                let pid = proj.project_id.as_str();
                                let sha: String = proj.audited_commit.chars().take(10).collect();
                                view! {
                                    <article class="voxel-panel-deepslate border-2 border-[#3f4756] p-4 flex flex-col justify-between space-y-3 min-w-0">
                                        <div class="space-y-2">
                                            <div class="flex items-center justify-between gap-2">
                                                <VoxelBadge tone=VoxelBadgeTone::Cyan>{proj.language.clone()}</VoxelBadge>
                                                <span class="font-mono text-[10px] text-amber-300">{sha}</span>
                                            </div>
                                            <h3 class="font-pixel text-xs text-white uppercase">{proj.display_name.clone()}</h3>
                                            <p class="font-mono text-xs text-zinc-300 leading-relaxed">{proj.purpose.clone()}</p>
                                        </div>
                                        <a href=format!("/handoff/{pid}") class="voxel-btn voxel-btn-gold px-3 py-1.5 text-[10px] font-pixel text-center">
                                            "OPEN HANDOVER"
                                        </a>
                                    </article>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>

                {first_proj.map(|p| {
                    let mod_path = p.entry_points.first().map(|e| e.path.clone()).unwrap_or_else(|| "README.md".to_string());
                    view! {
                        <DraftQuestionBuilder
                            project_id=p.project_id.as_str().to_string()
                            project_name=p.display_name.clone()
                            default_module=mod_path
                            audited_commit=p.audited_commit.clone()
                        />
                    }
                })}
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn HandoffOwnershipPage() -> impl IntoView {
    let health = get_handoff_registry_health();

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar />
            <main id="main-content" class="flex-1 w-full max-w-6xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <VoxelBadge tone=VoxelBadgeTone::Amber>{format!("{} WITHHELD // {} PUBLISHED", health.ownership_withheld, health.ownership_published)}</VoxelBadge>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">"OWNERSHIP LEDGER"</h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300">
                        "Claims failing publication gating remain explicitly marked WITHHELD alongside the exact missing evidence or approval required."
                    </p>
                    <HandoffNavBar active="/handoff/ownership" />
                </header>

                <section class="space-y-4">
                    <h2 class="font-pixel text-xs text-amber-300 uppercase">"Audited Ownership Records"</h2>
                    {OWNERSHIP_RECORDS
                        .iter()
                        .map(|rec| {
                            let decision = evaluate_ownership_publication(rec);
                            let status = if decision.publishable { "PUBLISHED" } else { "WITHHELD" };
                            view! {
                                <VoxelPanel material=VoxelPanelMaterial::Carbon title=rec.title.clone() title_lamp=if decision.publishable { VoxelLampTone::Emerald } else { VoxelLampTone::Amber }>
                                    <div class="space-y-2 font-mono text-xs">
                                        <div class="flex flex-wrap items-center gap-2">
                                            <VoxelBadge tone=if decision.publishable { VoxelBadgeTone::Emerald } else { VoxelBadgeTone::Red }>{status}</VoxelBadge>
                                            <span class="text-cyan-300">{rec.project_id.as_str()}</span>
                                            <span class="text-zinc-400">{format!("Verification: {:?}", rec.verification_state)}</span>
                                        </div>
                                        <h3 class="font-pixel text-[11px] text-white uppercase">{rec.title.clone()}</h3>
                                        <p class="text-zinc-300">{rec.problem.clone()}</p>
                                        <p class="text-amber-200 border-l-2 border-amber-400 pl-3">{format!("Withholding reason: {}", rec.withholding_reason)}</p>
                                        {(!decision.reasons.is_empty()).then(|| view! {
                                            <ul class="list-disc pl-5 text-[11px] text-zinc-400">
                                                {decision.reasons.into_iter().map(|r| view! { <li>{r}</li> }).collect_view()}
                                            </ul>
                                        })}
                                    </div>
                                </VoxelPanel>
                            }
                        })
                        .collect_view()}
                </section>
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn HandoffDecisionsPage() -> impl IntoView {
    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar />
            <main id="main-content" class="flex-1 w-full max-w-6xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <VoxelBadge tone=VoxelBadgeTone::Cyan>"HANDOFF // DECISION COURT"</VoxelBadge>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">"ARCHITECTURE DECISIONS"</h1>
                    <HandoffNavBar active="/handoff/decisions" />
                </header>
                <section class="space-y-4">
                    <h2 class="font-pixel text-xs text-cyan-300 uppercase">{format!("{} Recorded Decisions", DECISION_RECORDS.len())}</h2>
                    {DECISION_RECORDS
                        .iter()
                        .map(|d| view! {
                            <VoxelPanel material=VoxelPanelMaterial::Carbon title=d.title.clone() title_lamp=VoxelLampTone::Cyan>
                                <div class="space-y-3 font-mono text-xs">
                                    <h3 class="font-pixel text-[11px] text-white">{d.title.clone()}</h3>
                                    <p class="text-zinc-300">{d.context.clone()}</p>
                                    <p class="text-emerald-200">{format!("Rationale ({:?}): {}", d.rationale_provenance, d.rationale)}</p>
                                    <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
                                        {d.alternatives.iter().map(|alt| view! {
                                            <div class=if alt.id == d.selected_alternative_id {
                                                "p-3 border border-emerald-500/60 bg-emerald-950/20 space-y-1"
                                            } else {
                                                "p-3 border border-[#2d333d] bg-[#121418] space-y-1"
                                            }>
                                                <div class="font-bold text-white">{format!("{} {}", alt.title, if alt.id == d.selected_alternative_id { "[SELECTED]" } else { "" })}</div>
                                                <div class="text-zinc-400 text-[11px]">{alt.advantages.join("; ")}</div>
                                            </div>
                                        }).collect_view()}
                                    </div>
                                    <div class="text-[11px] text-amber-200">{format!("Reopen when: {}", d.reconsideration_conditions.join(" | "))}</div>
                                </div>
                            </VoxelPanel>
                        })
                        .collect_view()}
                </section>
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn HandoffReviewsPage() -> impl IntoView {
    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar />
            <main id="main-content" class="flex-1 w-full max-w-6xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <VoxelBadge tone=VoxelBadgeTone::Emerald>"HANDOFF // CODE REVIEW WORKBENCH"</VoxelBadge>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">"CODE REVIEW WORKBENCH"</h1>
                    <HandoffNavBar active="/handoff/reviews" />
                </header>
                <section class="space-y-4">
                    <h2 class="font-pixel text-xs text-emerald-300 uppercase">{format!("{} Review Cases", REVIEW_CASES.len())}</h2>
                    {REVIEW_CASES
                        .iter()
                        .map(|rc| {
                            let pub_dec = evaluate_review_case_publication(rc);
                            let ctype = match rc.case_type {
                                ReviewCaseType::VerifiedHistorical => "VERIFIED HISTORICAL",
                                ReviewCaseType::EducationalExercise => "EDUCATIONAL EXERCISE",
                            };
                            view! {
                                <VoxelPanel material=VoxelPanelMaterial::Carbon title=rc.title.clone() title_lamp=VoxelLampTone::Emerald>
                                    <div class="space-y-3 font-mono text-xs min-w-0">
                                        <div class="flex flex-wrap gap-2">
                                            <VoxelBadge tone=VoxelBadgeTone::Cyan>{ctype}</VoxelBadge>
                                            <VoxelBadge tone=if pub_dec.publishable { VoxelBadgeTone::Emerald } else { VoxelBadgeTone::Amber }>
                                                {if pub_dec.publishable { "PUBLISHED" } else { "WITHHELD" }}
                                            </VoxelBadge>
                                        </div>
                                        <h3 class="font-pixel text-[11px] text-white">{rc.title.clone()}</h3>
                                        <p class="text-zinc-300">{rc.requirement.clone()}</p>
                                        <div class="grid grid-cols-1 lg:grid-cols-2 gap-3 min-w-0">
                                            <div class="min-w-0 space-y-1">
                                                <div class="text-[10px] text-red-300">{rc.before.label.clone()}</div>
                                                <pre class="bg-[#0b0d12] border border-red-500/30 p-3 text-[11px] text-zinc-200 overflow-x-auto max-w-full whitespace-pre-wrap break-words">{rc.before.code.clone()}</pre>
                                            </div>
                                            <div class="min-w-0 space-y-1">
                                                <div class="text-[10px] text-emerald-300">{rc.after.label.clone()}</div>
                                                <pre class="bg-[#0b0d12] border border-emerald-500/30 p-3 text-[11px] text-zinc-200 overflow-x-auto max-w-full whitespace-pre-wrap break-words">{rc.after.code.clone()}</pre>
                                            </div>
                                        </div>
                                        <div class="text-[11px] text-zinc-400">{rc.provenance_note.clone()}</div>
                                    </div>
                                </VoxelPanel>
                            }
                        })
                        .collect_view()}
                </section>
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn HandoffWalkthroughsPage() -> impl IntoView {
    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar />
            <main id="main-content" class="flex-1 w-full max-w-6xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <VoxelBadge tone=VoxelBadgeTone::Amber>"HANDOFF // WALKTHROUGH LIBRARY"</VoxelBadge>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">"TECHNICAL WALKTHROUGHS"</h1>
                    <p class="font-mono text-xs text-zinc-300">"Planned engineering recordings — none are published until real candidate audio/video exists."</p>
                    <HandoffNavBar active="/handoff/walkthroughs" />
                </header>
                <section class="space-y-4">
                    <h2 class="font-pixel text-xs text-amber-300 uppercase">{format!("{} Planned Walkthroughs", WALKTHROUGHS.len())}</h2>
                    {WALKTHROUGHS
                        .iter()
                        .map(|w| {
                            let dec = evaluate_walkthrough_publication(w);
                            view! {
                                <VoxelPanel material=VoxelPanelMaterial::Deepslate title=w.title.clone() title_lamp=VoxelLampTone::Amber>
                                    <div class="space-y-2 font-mono text-xs">
                                        <div class="flex flex-wrap gap-2">
                                            <VoxelBadge tone=VoxelBadgeTone::Amber>{format!("{:?}", w.status)}</VoxelBadge>
                                            <VoxelBadge tone=if dec.publishable { VoxelBadgeTone::Emerald } else { VoxelBadgeTone::Red }>
                                                {if dec.publishable { "PUBLISHED" } else { "NOT RECORDED" }}
                                            </VoxelBadge>
                                        </div>
                                        <h3 class="font-pixel text-[11px] text-white">{w.subject.clone()}</h3>
                                        <ul class="list-disc pl-5 text-zinc-300">
                                            {w.chapters.iter().map(|c| view! { <li>{format!("{}: {}", c.title, c.summary)}</li> }).collect_view()}
                                        </ul>
                                    </div>
                                </VoxelPanel>
                            }
                        })
                        .collect_view()}
                </section>
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn HandoffTasksPage() -> impl IntoView {
    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar />
            <main id="main-content" class="flex-1 w-full max-w-6xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <VoxelBadge tone=VoxelBadgeTone::Gold>"HANDOFF // WORK ORDERS"</VoxelBadge>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">"BOUNDED ENGINEERING TASKS"</h1>
                    <HandoffNavBar active="/handoff/tasks" />
                </header>
                <section class="space-y-4">
                    <h2 class="font-pixel text-xs text-amber-300 uppercase">{format!("{} Scoped Starter Tasks", ENGINEERING_TASKS.len())}</h2>
                    {ENGINEERING_TASKS
                        .iter()
                        .map(|t| view! {
                            <VoxelPanel material=VoxelPanelMaterial::Carbon title=t.title.clone() title_lamp=VoxelLampTone::Cyan>
                                <div class="space-y-2 font-mono text-xs">
                                    <div class="flex flex-wrap gap-2">
                                        <VoxelBadge tone=VoxelBadgeTone::Cyan>{t.project_id.as_str()}</VoxelBadge>
                                        <VoxelBadge tone=VoxelBadgeTone::Amber>{format!("{:?}", t.status)}</VoxelBadge>
                                    </div>
                                    <h3 class="font-pixel text-[11px] text-white">{t.title.clone()}</h3>
                                    <p class="text-zinc-300">{t.problem.clone()}</p>
                                    <div class="text-emerald-200">{format!("Expected outcome: {}", t.expected_outcome)}</div>
                                    <ul class="list-disc pl-5 text-zinc-400">
                                        {t.acceptance_criteria.iter().map(|c| view! { <li>{c.clone()}</li> }).collect_view()}
                                    </ul>
                                </div>
                            </VoxelPanel>
                        })
                        .collect_view()}
                </section>
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn HandoffFeedbackPage() -> impl IntoView {
    let publishable: Vec<_> = FEEDBACK_RECORDS
        .iter()
        .filter(|f| evaluate_feedback_publication(f).publishable)
        .collect();

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar />
            <main id="main-content" class="flex-1 w-full max-w-6xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <VoxelBadge tone=VoxelBadgeTone::Cyan>"HANDOFF // FEEDBACK LEDGER"</VoxelBadge>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">"ENGINEERING FEEDBACK & IMPACT"</h1>
                    <HandoffNavBar active="/handoff/feedback" />
                </header>
                <VoxelPanel material=VoxelPanelMaterial::Carbon title="CONSENTED FEEDBACK RECORDS" title_lamp=VoxelLampTone::Amber>
                    <div class="space-y-3 font-mono text-xs">
                        <h2 class="font-pixel text-[11px] text-white uppercase">{format!("{} Published Records", publishable.len())}</h2>
                        {if publishable.is_empty() {
                            view! {
                                <p class="text-zinc-300 leading-relaxed">
                                    "No external feedback records currently carry publication consent. Synthetic testimonials or fabricated user quotes are never inserted to fill this page."
                                </p>
                            }.into_any()
                        } else {
                            view! {
                                <div class="space-y-2">
                                    {publishable.into_iter().map(|f| view! {
                                        <div class="p-3 bg-[#121418] border border-[#2d333d]">
                                            <div class="text-cyan-300">{f.anonymised_context.clone()}</div>
                                            <div class="text-zinc-200">{f.reported_issue.clone()}</div>
                                            <div class="text-emerald-300">{f.outcome.clone()}</div>
                                        </div>
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }}
                    </div>
                </VoxelPanel>
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn HandoffProjectPage() -> impl IntoView {
    let params = use_params_map();
    move || {
        let project_slug = params.get().get("project").unwrap_or_default();
        let Some(proj) = PROJECT_HANDOFFS
            .iter()
            .find(|p| p.project_id.as_str() == project_slug)
        else {
            return view! { <NotFoundPage /> }.into_any();
        };
        let pid = proj.project_id.as_str().to_string();
        let capsules = executable_capsules_for(&pid);
        let candidates = source_only_reactors_for(&pid);
        let default_mod = proj
            .entry_points
            .first()
            .map(|e| e.path.clone())
            .unwrap_or_else(|| "README.md".to_string());
        let short_sha: String = proj.audited_commit.chars().take(10).collect();

        view! {
            <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
                <PortfolioNav />
                <RedstoneStatusBar status="ONBOARDING PACK" location=proj.display_name.clone() badge_text=short_sha.clone() badge_label="ALL HANDOFFS" badge_href="/handoff" />
                <main id="main-content" class="flex-1 w-full max-w-6xl mx-auto px-4 sm:px-6 py-8 space-y-6 min-w-0">
                    <header class="space-y-3">
                        <div class="flex flex-wrap gap-2">
                            <VoxelBadge tone=VoxelBadgeTone::Cyan>{proj.language.clone()}</VoxelBadge>
                            <VoxelBadge tone=VoxelBadgeTone::Amber>{format!("{:?}", proj.onboarding_status)}</VoxelBadge>
                        </div>
                        <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">{proj.display_name.clone()}</h1>
                        <p class="font-mono text-xs sm:text-sm text-zinc-300">{proj.purpose.clone()}</p>
                        <HandoffNavBar active="/handoff" />
                    </header>

                    <VoxelPanel material=VoxelPanelMaterial::Carbon title="ARCHITECTURE & ENTRY POINTS" title_lamp=VoxelLampTone::Cyan>
                        <div class="space-y-4 font-mono text-xs">
                            <h2 class="font-pixel text-[11px] text-white uppercase">"Entry Points"</h2>
                            <div class="overflow-x-auto max-w-full">
                                <table class="w-full min-w-[460px] text-left border-collapse">
                                    <thead>
                                        <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px]">
                                            <th class="py-2 pr-3">"Path"</th>
                                            <th class="py-2">"Role"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {proj.entry_points.iter().map(|ep| view! {
                                            <tr class="border-b border-[#222730]">
                                                <td class="py-2 pr-3 text-cyan-300 break-all">{ep.path.clone()}</td>
                                                <td class="py-2 text-zinc-300">{ep.role.clone()}</td>
                                            </tr>
                                        }).collect_view()}
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    </VoxelPanel>

                    <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 min-w-0">
                        <VoxelPanel material=VoxelPanelMaterial::Deepslate title="SETUP COMMANDS" title_lamp=VoxelLampTone::Amber>
                            <div class="space-y-2 font-mono text-xs">
                                <h2 class="font-pixel text-[10px] text-amber-300 uppercase">"Verified Setup Status"</h2>
                                <p class="text-[11px] text-zinc-400">{proj.onboarding_status_detail.clone()}</p>
                                {proj.setup.iter().map(|cmd| view! {
                                    <div class="p-2.5 bg-[#0b0d12] border border-[#2d333d] space-y-1">
                                        <code class="text-emerald-300 break-all block">{cmd.command.clone()}</code>
                                        <div class="text-[10px] text-zinc-400">{format!("{} ({:?})", cmd.description, cmd.status)}</div>
                                    </div>
                                }).collect_view()}
                            </div>
                        </VoxelPanel>

                        <VoxelPanel material=VoxelPanelMaterial::Deepslate title="SOURCECORE LINKS & LIMITS" title_lamp=VoxelLampTone::Emerald>
                            <div class="space-y-3 font-mono text-xs">
                                <h2 class="font-pixel text-[10px] text-emerald-300 uppercase">"Linked Reactors"</h2>
                                {capsules.into_iter().map(|c| view! {
                                    <a href=c.href class="block p-2.5 border border-emerald-500/40 bg-emerald-950/20 text-emerald-200 hover:underline">
                                        {format!("RUNNABLE: {}", c.title)}
                                    </a>
                                }).collect_view()}
                                {candidates.into_iter().map(|c| view! {
                                    <a href=format!("/sourcecore/{}", c.id) class="block p-2.5 border border-amber-500/40 bg-amber-950/20 text-amber-200 hover:underline">
                                        {format!("SOURCE_ONLY: {}", c.title)}
                                    </a>
                                }).collect_view()}
                                <ul class="list-disc pl-5 text-[11px] text-zinc-400">
                                    {proj.limitations.iter().map(|l| view! { <li>{l.clone()}</li> }).collect_view()}
                                </ul>
                            </div>
                        </VoxelPanel>
                    </div>

                    <DraftQuestionBuilder
                        project_id=pid
                        project_name=proj.display_name.clone()
                        default_module=default_mod
                        audited_commit=proj.audited_commit.clone()
                    />
                </main>
                <PortfolioFooter />
            </div>
        }.into_any()
    }
}
