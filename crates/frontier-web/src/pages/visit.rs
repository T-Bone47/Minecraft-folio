use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use frontier_core::visitor::{JourneyId, TourLength, guide_text, journeys, tour_route};
use frontier_data::{
    FACILITIES, PROJECT_EVIDENCE, PROJECT_EXHIBITS, SITE_COUNTS, SUPPORTING_SOURCES,
    get_facility_by_id,
};
use leptos::prelude::*;

const PERSONAS: &[(JourneyId, &str)] = &[
    (JourneyId::Recruiter, "recruiter"),
    (JourneyId::Developer, "developer"),
    (JourneyId::Aiml, "aiml"),
    (JourneyId::Enthusiast, "enthusiast"),
    (JourneyId::Explorer, "explorer"),
];

const ARCH_NODES: &[(&str, &str, &str, &str, &str)] = &[
    (
        "Providers",
        "providers",
        "Vendor adapters establish the ingestion boundary.",
        "Provider capability descriptors; provider-specific records",
        "Provider priority and failover are described in the repository.",
    ),
    (
        "Ingestion",
        "ingest",
        "Normalize, validate, deduplicate, record and persist incoming records.",
        "IngestPipeline.process(item: RawItem) -> int; publishes normalized Envelope records",
        "Normalization exceptions increment malformed counters and return 0. A 200,000-key LRU suppresses duplicates.",
    ),
    (
        "Canonical core",
        "core",
        "Shared models, enums, event envelope and deterministic event bus.",
        "Envelope: event_id, seq, event_type, session_id, source, source_timestamp, ingestion_timestamp, provenance_class, origin, dedupe_key, payload",
        "EventBus awaits subscribers inline in registration order. Subscriber exceptions are isolated; at most 100 error messages are retained.",
    ),
    (
        "Analysis",
        "analysis",
        "Deterministic timing, pace, gaps and session snapshot projections.",
        "SessionSnapshot; estimated tyre degradation",
        "Treat estimates as estimates; backtest determinism on recordings.",
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TourStatus {
    Idle,
    Active,
    Paused,
    Completed,
}

impl TourStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Completed => "completed",
        }
    }
}

fn format_tour_status(status: TourStatus, idx: usize, len: usize) -> String {
    format!("{} · Stop {} of {len}", status.as_str(), (idx + 1).min(len))
}

#[component]
pub fn VisitPage() -> impl IntoView {
    let tab = RwSignal::new(String::from("journey"));
    let selected_persona = RwSignal::new(JourneyId::Recruiter);
    let tour_length = RwSignal::new(TourLength::Short);
    let tour_status = RwSignal::new(TourStatus::Idle);
    let tour_index = RwSignal::new(0_usize);

    let selected_project = RwSignal::new(
        PROJECT_EVIDENCE
            .first()
            .map(|p| p.id.clone())
            .unwrap_or_default(),
    );
    let depth_level = RwSignal::new(0_usize);
    let pipeline_stage = RwSignal::new(0_usize);
    let arch_node = RwSignal::new(0_usize);

    let live_repo = PROJECT_EVIDENCE
        .iter()
        .find(|p| p.id == "live-f1-intelligence")
        .and_then(|p| p.repository.clone())
        .unwrap_or_else(|| "https://github.com/T-Bone47/live-f1-intelligence".to_string());

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-[#f4f4f5] font-sans">
            <PortfolioNav />
            <RedstoneStatusBar
                status=format!("CAMPUS GUIDE: {} FACILITIES", FACILITIES.len())
                location="5 VISITOR PERSONAS · 3 PROJECT DEPTHS"
                badge_text="WORLD"
                badge_label="ENTER 3D CAMPUS"
                badge_href="/world"
            />

            <main id="main-content" class="flex-1 max-w-5xl w-full mx-auto px-4 sm:px-6 py-8 sm:py-12 space-y-6 font-mono">
                <header class="mc-sign p-6 space-y-2">
                    <a href="/world" class="text-xs text-yellow-300 underline">"<- Enter voxel campus"</a>
                    <h1 class="font-pixel text-2xl sm:text-3xl text-white mc-text-shadow uppercase">
                        "Campus visitor field guide"
                    </h1>
                    <p class="text-xs text-zinc-300">
                        {format!("Navigate {} engineering systems across {} campus facilities without requiring WebGL.", SITE_COUNTS.systems, SITE_COUNTS.facilities)}
                    </p>
                </header>

                <div class="visitor-center space-y-6">
                    <nav aria-label="Campus field guide" class="flex flex-wrap gap-2">
                        {[
                            ("journey", "Journeys"),
                            ("projects", "Project exhibits"),
                            ("live", "Live F1 architecture"),
                            ("ignict", "IGNICT architecture"),
                            ("guides", "Meet the guides"),
                            ("evidence", "Evidence gallery"),
                        ]
                        .into_iter()
                        .map(|(id, label)| {
                            let id_click = id.to_string();
                            let id_aria = id.to_string();
                            view! {
                                <button
                                    type="button"
                                    aria-pressed=move || if tab.get() == id_aria { "true" } else { "false" }
                                    on:click=move |_| tab.set(id_click.clone())
                                >
                                    {label}
                                </button>
                            }
                        })
                        .collect_view()}
                    </nav>

                    {move || match tab.get().as_str() {
                        "guides" => {
                            let guides = guide_text();
                            view! {
                                <section class="visitor-content mc-gui-box p-6 space-y-4">
                                    <h2 class="font-pixel text-sm text-white uppercase">"Meet the campus guides"</h2>
                                    {guides
                                        .iter()
                                        .map(|(_, g)| {
                                            view! {
                                                <article class="space-y-1.5 border-t border-zinc-700 pt-3">
                                                    <h3 class="font-pixel text-xs text-amber-300">{g.name}</h3>
                                                    <p class="text-xs text-zinc-300">{g.intro}</p>
                                                    <a href="/world" class="text-xs text-cyan-300 underline">"Visit the campus"</a>
                                                </article>
                                            }
                                        })
                                        .collect_view()}
                                </section>
                            }
                            .into_any()
                        }
                        "projects" => {
                            view! {
                                <section class="visitor-content mc-gui-box p-6 space-y-5">
                                    <div class="flex flex-wrap items-center gap-3">
                                        <label class="text-xs text-zinc-300 flex flex-wrap items-center gap-2">
                                            <span>"Project"</span>
                                            <select
                                                on:change=move |ev| {
                                                    selected_project.set(event_target_value(&ev));
                                                    depth_level.set(0);
                                                    pipeline_stage.set(0);
                                                }
                                            >
                                                {PROJECT_EVIDENCE
                                                    .iter()
                                                    .map(|p| {
                                                        let pid = p.id.clone();
                                                        let selected = selected_project.get_untracked() == pid;
                                                        view! {
                                                            <option value=pid selected=selected>{p.name.clone()}</option>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </select>
                                        </label>
                                    </div>

                                    {move || {
                                        let pid = selected_project.get();
                                        let Some(exhibit) = PROJECT_EXHIBITS.iter().find(|x| x.id == pid) else {
                                            return view! { <p>"Project evidence unavailable."</p> }.into_any();
                                        };
                                        let lvl = depth_level.get();
                                        let flow = exhibit.project.architecture.pipeline.clone().unwrap_or_default();
                                        let stg = pipeline_stage.get().min(flow.len().saturating_sub(1));
                                        let repo = exhibit.evidence.repository.clone();
                                        let doc = exhibit.evidence.documentation.clone();

                                        view! {
                                            <article class="space-y-4">
                                                <h2 class="font-pixel text-base text-white">{exhibit.evidence.name.clone()}</h2>
                                                <p class="visitor-note text-xs text-zinc-300">
                                                    {format!("{} Extended narratives below are author-reported.", exhibit.evidence.review)}
                                                </p>
                                                <nav aria-label="Project depth" class="flex flex-wrap gap-2">
                                                    {exhibit
                                                        .levels
                                                        .iter()
                                                        .enumerate()
                                                        .map(|(i, label)| {
                                                            let lbl = format!("{}. {label}", i + 1);
                                                            view! {
                                                                <button
                                                                    type="button"
                                                                    aria-pressed=move || if depth_level.get() == i { "true" } else { "false" }
                                                                    on:click=move |_| depth_level.set(i)
                                                                >
                                                                    {lbl}
                                                                </button>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </nav>

                                                {match lvl {
                                                    0 => view! {
                                                        <div class="space-y-3 text-xs text-zinc-300">
                                                            <h3 class="font-pixel text-xs text-amber-300">"Problem"</h3>
                                                            <p>{exhibit.evidence.problem.clone()}</p>
                                                            <h3 class="font-pixel text-xs text-amber-300">"Solution"</h3>
                                                            <p>{exhibit.project.system_overview.clone()}</p>
                                                            <h3 class="font-pixel text-xs text-amber-300">"Contribution"</h3>
                                                            <p>{exhibit.evidence.implementation.clone()}</p>
                                                            <h3 class="font-pixel text-xs text-amber-300">"Outcome and evidence"</h3>
                                                            <p>{exhibit.project.results_and_evidence.clone()}</p>
                                                            <ul class="space-y-1">
                                                                {exhibit
                                                                    .evidence
                                                                    .outcomes
                                                                    .iter()
                                                                    .map(|m| view! { <li>{format!("{}: {} ({})", m.label, m.value, m.grade)}</li> })
                                                                    .collect_view()}
                                                            </ul>
                                                        </div>
                                                    }.into_any(),
                                                    1 => view! {
                                                        <div class="space-y-3 text-xs text-zinc-300">
                                                            <h3 class="font-pixel text-xs text-amber-300">"Explore the data flow"</h3>
                                                            <p>"Interactive reading of the documented project architecture; this is not a live deployment."</p>
                                                            {if !flow.is_empty() {
                                                                let current = flow[stg].clone();
                                                                let upstream = if stg > 0 { flow[stg - 1].label.clone() } else { "Source boundary".to_string() };
                                                                let downstream = flow.get(stg + 1).map(|s| s.label.clone()).unwrap_or_else(|| "Output boundary".to_string());
                                                                let detail = current.children.unwrap_or_default().join(" -> ");
                                                                view! {
                                                                    <div class="space-y-3">
                                                                        <nav class="flex flex-wrap gap-2">
                                                                            {flow
                                                                                .iter()
                                                                                .enumerate()
                                                                                .map(|(i, s)| {
                                                                                    let lbl = format!("{} · {}", i + 1, s.label);
                                                                                    view! {
                                                                                        <button
                                                                                            type="button"
                                                                                            aria-pressed=move || if pipeline_stage.get() == i { "true" } else { "false" }
                                                                                            on:click=move |_| pipeline_stage.set(i)
                                                                                        >
                                                                                            {lbl}
                                                                                        </button>
                                                                                    }
                                                                                })
                                                                                .collect_view()}
                                                                        </nav>
                                                                        <div class="mc-slot-box p-4 space-y-1" aria-live="polite">
                                                                            <h4 class="font-pixel text-[11px] text-white">{current.label}</h4>
                                                                            <p>{if detail.is_empty() { exhibit.project.architecture.summary.clone() } else { detail }}</p>
                                                                            <p class="text-zinc-400">{format!("Upstream: {upstream} -> downstream: {downstream}")}</p>
                                                                        </div>
                                                                    </div>
                                                                }.into_any()
                                                            } else {
                                                                view! { <p>{exhibit.project.architecture.summary.clone()}</p> }.into_any()
                                                            }}
                                                            <a href="/world" class="text-cyan-300 underline">"Visit the related engineering demonstrations"</a>
                                                        </div>
                                                    }.into_any(),
                                                    _ => view! {
                                                        <div class="space-y-3 text-xs text-zinc-300">
                                                            <h3 class="font-pixel text-xs text-amber-300">"Architecture and algorithms"</h3>
                                                            <p>{exhibit.evidence.architecture.clone()}</p>
                                                            <p>{exhibit.project.engineering_approach.clone()}</p>
                                                            <h3 class="font-pixel text-xs text-amber-300">"Design trade-offs"</h3>
                                                            {exhibit
                                                                .project
                                                                .engineering_decisions
                                                                .clone()
                                                                .unwrap_or_default()
                                                                .into_iter()
                                                                .map(|d| view! { <p><strong>{format!("{}: ", d.title)}</strong>{d.rationale}</p> })
                                                                .collect_view()}
                                                            <h3 class="font-pixel text-xs text-amber-300">"Tests and validation"</h3>
                                                            <p>{exhibit.project.validation_strategy.clone()}</p>
                                                            <h3 class="font-pixel text-xs text-amber-300">"Limitations"</h3>
                                                            <p>{exhibit.project.limitations.clone()}</p>
                                                            <div class="flex flex-wrap gap-3 pt-2">
                                                                <a href=format!("/projects/{}", exhibit.project.slug) class="text-cyan-300 underline">"Full case study"</a>
                                                                <a href="/engineering" class="text-cyan-300 underline">"Local methods and tests"</a>
                                                            </div>
                                                        </div>
                                                    }.into_any(),
                                                }}

                                                <div class="pt-3 border-t border-zinc-700 flex flex-wrap gap-3 text-xs">
                                                    {repo.map(|u| view! { <a href=u target="_blank" rel="noopener noreferrer" class="text-cyan-300 underline">"Source repository"</a> })}
                                                    {doc.map(|u| view! { <a href=u target="_blank" rel="noopener noreferrer" class="text-cyan-300 underline">"Documentation"</a> })}
                                                </div>
                                            </article>
                                        }
                                        .into_any()
                                    }}
                                </section>
                            }
                            .into_any()
                        }
                        "evidence" => view! {
                            <section class="visitor-content mc-gui-box p-6 space-y-4">
                                <h2 class="font-pixel text-sm text-white uppercase">"Engineering evidence gallery"</h2>
                                <p class="text-xs text-zinc-300">
                                    "Repository-reported measurements are not independently reproduced benchmarks. Professional history and education are author-supplied in the recruiter profile. No independently verified hackathon award evidence has been supplied."
                                </p>
                                {PROJECT_EVIDENCE
                                    .iter()
                                    .map(|p| {
                                        let repo = p.repository.clone();
                                        view! {
                                            <article class="border-t border-zinc-700 pt-3 space-y-1 text-xs">
                                                <h3 class="font-pixel text-xs text-amber-300">{p.name.clone()}</h3>
                                                <p class="text-zinc-300">{p.review.clone()}</p>
                                                <div class="text-zinc-400">
                                                    {p.outcomes.iter().map(|m| view! { <div>{format!("{} · {} · {}", m.value, m.label, m.grade)}</div> }).collect_view()}
                                                </div>
                                                <div class="flex flex-wrap gap-3 pt-1">
                                                    {repo.map(|u| view! { <a href=u target="_blank" rel="noopener noreferrer" class="text-cyan-300 underline">"Inspect source evidence"</a> })}
                                                    <a href=format!("/projects/{}", p.id) class="text-cyan-300 underline">"Milestones, decisions and limitations"</a>
                                                </div>
                                            </article>
                                        }
                                    })
                                    .collect_view()}
                            </section>
                        }
                        .into_any(),
                        "ignict" => view! {
                            <section class="visitor-content mc-gui-box p-6 space-y-3 text-xs">
                                <h2 class="font-pixel text-sm text-white uppercase">"IGNICT / evidence awaiting source"</h2>
                                <p class="text-zinc-300">{SUPPORTING_SOURCES.ignict.review.clone()}</p>
                                <p class="text-zinc-400">
                                    "Components, APIs, schemas and failure handling cannot be verified from an empty repository. This exhibit intentionally contains no invented architecture."
                                </p>
                                <a href=SUPPORTING_SOURCES.ignict.repository.clone() target="_blank" rel="noopener noreferrer" class="text-cyan-300 underline">
                                    "Inspect public repository"
                                </a>
                            </section>
                        }
                        .into_any(),
                        "live" => {
                            let repo_for_node = live_repo.clone();
                            view! {
                                <section class="visitor-content mc-gui-box p-6 space-y-4 text-xs">
                                    <h2 class="font-pixel text-sm text-white uppercase">"Live F1 / architecture museum"</h2>
                                    <p class="text-zinc-300">
                                        "Repository-documented structure. Select a physical subsystem and follow its data boundary. This exhibit does not run the external backend."
                                    </p>
                                    <nav aria-label="Architecture components" class="flex flex-wrap gap-2">
                                        {ARCH_NODES
                                            .iter()
                                            .enumerate()
                                            .map(|(i, (name, _, _, _, _))| {
                                                let lbl = format!("{}. {name}", i + 1);
                                                view! {
                                                    <button
                                                        type="button"
                                                        aria-pressed=move || if arch_node.get() == i { "true" } else { "false" }
                                                        on:click=move |_| arch_node.set(i)
                                                    >
                                                        {lbl}
                                                    </button>
                                                }
                                            })
                                            .collect_view()}
                                    </nav>
                                    {move || {
                                        let i = arch_node.get() % ARCH_NODES.len();
                                        let (name, path, resp, schema, fail) = ARCH_NODES[i];
                                        let link = format!(
                                            "{repo_for_node}/{}/main/backend/app/{path}{}",
                                            if i == 1 || i == 2 { "blob" } else { "tree" },
                                            match i {
                                                1 => "/pipeline.py",
                                                2 => "/events.py",
                                                _ => "",
                                            }
                                        );
                                        let trace = ARCH_NODES
                                            .iter()
                                            .enumerate()
                                            .map(|(k, (n, _, _, _, _))| if k == i { format!("[{n}]") } else { (*n).to_string() })
                                            .collect::<Vec<_>>()
                                            .join(" -> ");
                                        view! {
                                            <div class="mc-slot-box p-4 space-y-2" aria-live="polite">
                                                <h3 class="font-pixel text-xs text-amber-300">{name}</h3>
                                                <p>{resp}</p>
                                                <h4 class="font-pixel text-[10px] text-cyan-300 pt-1">"Interface / schema boundary"</h4>
                                                <p class="break-words">{schema}</p>
                                                <h4 class="font-pixel text-[10px] text-emerald-300 pt-1">"Failure handling"</h4>
                                                <p>{fail}</p>
                                                <a href=link target="_blank" rel="noopener noreferrer" class="text-cyan-300 underline inline-block pt-1">
                                                    "Inspect component source"
                                                </a>
                                                <p class="text-zinc-400 pt-1">{trace}</p>
                                            </div>
                                        }
                                    }}
                                    <button type="button" on:click=move |_| arch_node.update(|i| *i = (*i + 1) % ARCH_NODES.len())>
                                        "Trace next data boundary"
                                    </button>
                                </section>
                            }
                            .into_any()
                        }
                        _ => {
                            let all_journeys = journeys();
                            let guides = guide_text();
                            view! {
                                <section class="visitor-content mc-gui-box p-6 space-y-4">
                                    <h2 class="font-pixel text-sm text-white uppercase">"Choose your campus journey"</h2>
                                    <p class="text-xs text-zinc-300">
                                        "Optional directions through one shared world. Every exhibit remains available. Changing journeys resets only the tour."
                                    </p>

                                    <nav aria-label="Visitor journeys" class="flex flex-wrap gap-2">
                                        {PERSONAS
                                            .iter()
                                            .map(|(pid, key)| {
                                                let j_name = all_journeys.get(*key).map(|j| j.name).unwrap_or(*key);
                                                let persona = *pid;
                                                view! {
                                                    <button
                                                        type="button"
                                                        aria-pressed=move || if selected_persona.get() == persona { "true" } else { "false" }
                                                        on:click=move |_| {
                                                            selected_persona.set(persona);
                                                            tour_status.set(TourStatus::Idle);
                                                            tour_index.set(0);
                                                        }
                                                    >
                                                        {j_name}
                                                    </button>
                                                }
                                            })
                                            .collect_view()}
                                    </nav>

                                    <p class="text-xs text-zinc-300">
                                        {move || {
                                            let key = selected_persona.get().as_str();
                                            all_journeys.get(key).map(|j| j.description).unwrap_or("")
                                        }}
                                    </p>

                                    <div class="flex flex-wrap gap-2">
                                        <button
                                            type="button"
                                            on:click=move |_| {
                                                tour_length.set(TourLength::Short);
                                                tour_index.set(0);
                                                tour_status.set(TourStatus::Active);
                                            }
                                        >
                                            "Start short tour"
                                        </button>
                                        <button
                                            type="button"
                                            on:click=move |_| {
                                                tour_length.set(TourLength::Long);
                                                tour_index.set(0);
                                                tour_status.set(TourStatus::Active);
                                            }
                                        >
                                            "Start long tour"
                                        </button>
                                    </div>

                                    {move || {
                                        let st = tour_status.get();
                                        if st == TourStatus::Idle {
                                            return view! { <div></div> }.into_any();
                                        }
                                        let route = tour_route(selected_persona.get(), tour_length.get());
                                        let idx = tour_index.get().min(route.len().saturating_sub(1));
                                        let fid = route.get(idx).copied().unwrap_or("hq");
                                        let fac = get_facility_by_id(fid);
                                        let guide = guides.get(fid);
                                        let len = route.len();
                                        view! {
                                            <div class="mc-slot-box p-4 space-y-3 text-xs">
                                                <p role="status" class="text-amber-300 font-pixel text-[10px]">
                                                    {format_tour_status(st, idx, len)}
                                                </p>
                                                <ol class="space-y-1 pl-4 list-decimal">
                                                    {route
                                                        .iter()
                                                        .enumerate()
                                                        .map(|(i, id)| {
                                                            let fname = get_facility_by_id(id).map(|f| f.name.as_str()).unwrap_or(*id);
                                                            let mark = if i < idx || st == TourStatus::Completed { " ✓" } else { "" };
                                                            view! {
                                                                <li aria-current=(i == idx && st != TourStatus::Completed).then_some("step")>
                                                                    {format!("{fname}{mark}")}
                                                                </li>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </ol>
                                                {(st != TourStatus::Completed).then(|| {
                                                    let heading = format!(
                                                        "{} / {}",
                                                        guide.map(|g| g.name).unwrap_or("Guide"),
                                                        fac.map(|f| f.name.as_str()).unwrap_or(fid)
                                                    );
                                                    let intro = guide.map(|g| g.intro).unwrap_or("");
                                                    let wp = fac.map(|f| format!("Waypoint: {:.0}, {:.0}", f.approach_position[0], f.approach_position[2])).unwrap_or_default();
                                                    view! {
                                                        <div class="space-y-2 border-t border-zinc-700 pt-3">
                                                            <h3 class="font-pixel text-xs text-white">{heading}</h3>
                                                            <p class="text-zinc-300">{intro}</p>
                                                            <p class="text-zinc-400">{wp}</p>
                                                            <div class="flex flex-wrap gap-2">
                                                                <button
                                                                    type="button"
                                                                    disabled=st != TourStatus::Active
                                                                    on:click=move |_| {
                                                                        let next = idx + 1;
                                                                        if next >= len {
                                                                            tour_status.set(TourStatus::Completed);
                                                                            tour_index.set(len.saturating_sub(1));
                                                                        } else {
                                                                            tour_index.set(next);
                                                                        }
                                                                    }
                                                                >
                                                                    "Read stop and continue"
                                                                </button>
                                                                {if st == TourStatus::Active {
                                                                    view! { <button type="button" on:click=move |_| tour_status.set(TourStatus::Paused)>"Pause tour"</button> }.into_any()
                                                                } else {
                                                                    view! { <button type="button" on:click=move |_| tour_status.set(TourStatus::Active)>"Resume tour"</button> }.into_any()
                                                                }}
                                                                <a href="/world" class="text-cyan-300 underline self-center px-2">"Enter world ->"</a>
                                                            </div>
                                                        </div>
                                                    }
                                                })}
                                                <button type="button" on:click=move |_| { tour_status.set(TourStatus::Idle); tour_index.set(0); }>
                                                    "Cancel tour"
                                                </button>
                                            </div>
                                        }
                                        .into_any()
                                    }}

                                    <p class="text-xs text-zinc-400 pt-2 border-t border-zinc-800">
                                        <a href="/recruiter" class="text-cyan-300 underline">"Identity, experience, education, skills and resume"</a>
                                        " · "
                                        <a href="/contact" class="text-cyan-300 underline">"Contact"</a>
                                        " · "
                                        <a href="/projects" class="text-cyan-300 underline">"All projects"</a>
                                    </p>
                                </section>
                            }
                            .into_any()
                        }
                    }}
                </div>
            </main>

            <PortfolioFooter />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tour_status_label_uses_lowercase_parity() {
        assert_eq!(
            format_tour_status(TourStatus::Active, 0, 3),
            "active · Stop 1 of 3"
        );
        assert_eq!(
            format_tour_status(TourStatus::Paused, 0, 3),
            "paused · Stop 1 of 3"
        );
        assert_eq!(
            format_tour_status(TourStatus::Completed, 2, 3),
            "completed · Stop 3 of 3"
        );
    }
}
