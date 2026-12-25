use crate::components::cli_modal::TerminalWindow;
use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelButton, VoxelButtonVariant, VoxelDataScreen, VoxelLampTone,
    VoxelPanel, VoxelPanelMaterial,
};
use crate::pages::about::AboutPage;
use crate::pages::contact::ContactPage;
use crate::pages::dossier::DossierPage;
use crate::pages::experience::ExperiencePage;
use crate::pages::experience_detail::ExperienceDetailPage;
use crate::pages::experience_evidence::ExperienceEvidencePage;
pub use crate::pages::home::{HomePage, HomePageBody};
pub use crate::pages::not_found::NotFoundPage;
use crate::pages::profile::ProfilePage;
use crate::pages::recruiter::RecruiterPage;
use crate::pages::summary::SummaryPage;
use crate::pages::visit::VisitPage;
use crate::pages::work::WorkPage;
use crate::pages::work_detail::WorkDetailPage;
use frontier_data::{SITE_COUNTS, SITE_IDENTITY};
use leptos::prelude::*;
use leptos_router::components::{Route, Routes};
use leptos_router::hooks::use_navigate;
use leptos_router::path;

/// Complete ordered route table mirroring `app/**/page.tsx` (static siblings precede `:param`).
pub const ALL_ROUTE_PATTERNS: &[&str] = &[
    "/",
    "/about",
    "/avatar",
    "/chaos",
    "/cli",
    "/contact",
    "/dossier",
    "/engineering",
    "/engineering/history",
    "/engineering/lab",
    "/engineering/xray",
    "/experience",
    "/experience/:slug/evidence",
    "/experience/:slug",
    "/forge",
    "/garage",
    "/handoff",
    "/handoff/decisions",
    "/handoff/feedback",
    "/handoff/ownership",
    "/handoff/reviews",
    "/handoff/tasks",
    "/handoff/walkthroughs",
    "/handoff/:project",
    "/multiverse",
    "/multiverse/:slug/engineering",
    "/multiverse/:slug",
    "/observatory",
    "/profile",
    "/projects",
    "/projects/:slug",
    "/proofcast",
    "/proofcast/:role",
    "/recruiter",
    "/roleforge",
    "/roleforge/defense",
    "/roleforge/defense/:track",
    "/roleforge/mission/:id",
    "/roleforge/passport",
    "/roleforge/review",
    "/roleforge/role/:slug",
    "/silicon",
    "/sourcecore",
    "/sourcecore/:capsule",
    "/strategy",
    "/summary",
    "/telemetry",
    "/visit",
    "/work",
    "/work/:slug",
    "/world",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteMeta {
    pub kicker: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub task_owner: &'static str,
}

pub fn resolve_route_meta(pathname: &str) -> RouteMeta {
    match pathname {
        "/" => RouteMeta {
            kicker: "CHROME ERA INDUSTRIAL COMMAND CONSOLE",
            title: SITE_IDENTITY.title,
            summary: "AI/ML engineering, software architecture, and motorsport telemetry systems built on deterministic Rust/WASM simulation.",
            task_owner: "Task 5 / Task 6",
        },
        "/about" => RouteMeta {
            kicker: "ENGINEER DOSSIER // BACKGROUND",
            title: "ABOUT ASISH OLIVER M",
            summary: "Engineering philosophy, academic background, and core systems disciplines.",
            task_owner: "Task 6",
        },
        "/avatar" => RouteMeta {
            kicker: "IDENTITY // PIXEL RIG",
            title: "AVATAR WORKBENCH",
            summary: "Interactive Chrome Era voxel engineer avatar preview and rigging controls.",
            task_owner: "Task 9",
        },
        "/chaos" => RouteMeta {
            kicker: "SYSTEMS DEFENSE // FAULT INJECTION",
            title: "CHAOS STRESS LAB",
            summary: "Burst flood, packet loss, and CPU stall resilience console backed by bounded-memory invariants.",
            task_owner: "Task 7",
        },
        "/cli" => RouteMeta {
            kicker: "INTERACTIVE SHELL // QUAKE CLI",
            title: "ENGINEERING CLI SHELL",
            summary: "Full-page Rust/WASM engineering command terminal powered by frontier_core::cli.",
            task_owner: "Task 5",
        },
        "/contact" => RouteMeta {
            kicker: "COMMUNICATIONS // DIRECT UPLINK",
            title: "CONTACT DOSSIER",
            summary: "Verified direct email, GitHub, LinkedIn, and Rust serverless contact dispatch.",
            task_owner: "Task 6",
        },
        "/dossier" => RouteMeta {
            kicker: "HIRING COMMITTEE // BRIEFING",
            title: "HIRING DOSSIER",
            summary: "Printable two-page executive briefing across motorsport, systems, AI/ML, and architecture tracks.",
            task_owner: "Task 6",
        },
        "/engineering" => RouteMeta {
            kicker: "ARCHITECTURE // OVERVIEW",
            title: "ENGINEERING INDEX",
            summary: "System architecture, telemetry pipelines, and numerical validation tooling.",
            task_owner: "Task 7",
        },
        "/engineering/history" => RouteMeta {
            kicker: "ENGINEERING // TIMELINE",
            title: "ENGINEERING HISTORY",
            summary: "Chronological milestone record and architecture evolution.",
            task_owner: "Task 7",
        },
        "/engineering/lab" => RouteMeta {
            kicker: "ENGINEERING // SANDBOX",
            title: "ENGINEERING LAB",
            summary: "Interactive numerical experiments and runtime verification benchmarks.",
            task_owner: "Task 7",
        },
        "/engineering/xray" => RouteMeta {
            kicker: "ENGINEERING // TELEMETRY TRACE",
            title: "SYSTEM X-RAY",
            summary: "Execution span diagnostics and hot-path latency inspection.",
            task_owner: "Task 7",
        },
        "/experience" => RouteMeta {
            kicker: "CAREER // VERIFIED RECORD",
            title: "EXPERIENCE & ROLES",
            summary: "Production internships, technical leadership, and measurable engineering outcomes.",
            task_owner: "Task 6",
        },
        "/forge" => RouteMeta {
            kicker: "WORKBENCH // ARCHITECTURE BUILDER",
            title: "SYSTEMS FORGE",
            summary: "Executable software architecture graph builder and simulation harness.",
            task_owner: "Task 7",
        },
        "/garage" => RouteMeta {
            kicker: "MOTORSPORT // VEHICLE DYNAMICS",
            title: "F1 GARAGE & SETUP BENCH",
            summary: "Aerodynamic wing balance, ground effect rake, and lap time sensitivity simulator.",
            task_owner: "Task 7",
        },
        "/handoff" => RouteMeta {
            kicker: "ONBOARDING // ENGINEERING HANDOFF",
            title: "FRONTIER HANDOFF",
            summary: "Project ownership maps, architecture decisions, reviews, and contributor walkthroughs.",
            task_owner: "Task 7",
        },
        "/handoff/decisions" => RouteMeta {
            kicker: "HANDOFF // ADR LEDGER",
            title: "ARCHITECTURE DECISIONS",
            summary: "Recorded technical decisions, trade-offs, and rationale.",
            task_owner: "Task 7",
        },
        "/handoff/feedback" => RouteMeta {
            kicker: "HANDOFF // NOTES",
            title: "ENGINEERING FEEDBACK",
            summary: "Review feedback loops and defect triage records.",
            task_owner: "Task 7",
        },
        "/handoff/ownership" => RouteMeta {
            kicker: "HANDOFF // SUBSYSTEMS",
            title: "CODEBASE OWNERSHIP",
            summary: "Module boundaries and maintenance ownership across systems.",
            task_owner: "Task 7",
        },
        "/handoff/reviews" => RouteMeta {
            kicker: "HANDOFF // QUALITY GATES",
            title: "ENGINEERING REVIEWS",
            summary: "Structured peer review checklists and acceptance criteria.",
            task_owner: "Task 7",
        },
        "/handoff/tasks" => RouteMeta {
            kicker: "HANDOFF // BACKLOG",
            title: "ONBOARDING TASKS",
            summary: "Scoped starter tasks for incoming contributors.",
            task_owner: "Task 7",
        },
        "/handoff/walkthroughs" => RouteMeta {
            kicker: "HANDOFF // GUIDES",
            title: "CODE WALKTHROUGHS",
            summary: "Guided paths through simulation, telemetry, and backend modules.",
            task_owner: "Task 7",
        },
        "/multiverse" => RouteMeta {
            kicker: "EXPLORATION // ALTERNATE TIMELINES",
            title: "ENGINEERING MULTIVERSE",
            summary: "Parallel system explorations across domains and deployment constraints.",
            task_owner: "Task 7",
        },
        "/observatory" => RouteMeta {
            kicker: "TELEMETRY // LIVE PULSE",
            title: "REPOSITORY OBSERVATORY",
            summary: "Five-repository engineering activity and build health snapshot.",
            task_owner: "Task 7",
        },
        "/profile" => RouteMeta {
            kicker: "IDENTITY // SPAWN DOSSIER",
            title: "ENGINEER PROFILE",
            summary: "Core skills, education, availability, and verified links.",
            task_owner: "Task 6",
        },
        "/projects" => RouteMeta {
            kicker: "CATALOG // CANONICAL SYSTEMS",
            title: "PROJECTS INDEX",
            summary: "Complete index of canonical engineering projects and evidence grades.",
            task_owner: "Task 6",
        },
        "/proofcast" => RouteMeta {
            kicker: "DOCUMENTARY // 60S BRIEFING",
            title: "PROOFCAST",
            summary: "Role-tailored interactive engineering walkthroughs.",
            task_owner: "Task 7",
        },
        "/recruiter" => RouteMeta {
            kicker: "FAST TRACK // 30-SECOND BRIEF",
            title: "RECRUITER BRIEFING",
            summary: "High-signal hiring summary, verified outcomes, and role-specific PDF resumes.",
            task_owner: "Task 6",
        },
        "/roleforge" => RouteMeta {
            kicker: "PROOF COMPILER // ROLE MATCHING",
            title: "ROLEFORGE WORKBENCH",
            summary: "Map job requirements directly to verifiable projects, commits, and metrics.",
            task_owner: "Task 7",
        },
        "/roleforge/defense" => RouteMeta {
            kicker: "ROLEFORGE // VERIFICATION",
            title: "DEFENSE ARENA",
            summary: "Stress-test engineering claims against trade-offs and failure modes.",
            task_owner: "Task 7",
        },
        "/roleforge/passport" => RouteMeta {
            kicker: "ROLEFORGE // CREDENTIALS",
            title: "EVIDENCE PASSPORT",
            summary: "Compiled proof artifact linking skills to auditable source evidence.",
            task_owner: "Task 7",
        },
        "/roleforge/review" => RouteMeta {
            kicker: "ROLEFORGE // AUDIT",
            title: "ROLEFORGE REVIEW",
            summary: "Structured readiness review before technical interviews.",
            task_owner: "Task 7",
        },
        "/silicon" => RouteMeta {
            kicker: "HARDWARE // REDSTONE TO SILICON",
            title: "VOXEL SILICON LAB",
            summary: "Boolean logic circuits, truth tables, and embedded firmware analogues.",
            task_owner: "Task 7",
        },
        "/sourcecore" => RouteMeta {
            kicker: "VAULT // PINNED SOURCE",
            title: "SOURCECORE VAULT",
            summary: "Cryptographically verified source capsules from real engineering projects.",
            task_owner: "Task 7",
        },
        "/strategy" => RouteMeta {
            kicker: "MOTORSPORT // MONTE CARLO",
            title: "RACE STRATEGY SIMULATOR",
            summary: "53-lap Monza tire degradation and pit stop optimizer across stochastic runs.",
            task_owner: "Task 7",
        },
        "/summary" => RouteMeta {
            kicker: "PRINTABLE // 1-PAGE RESUME",
            title: "EXECUTIVE SUMMARY",
            summary: "Single-page recruiter-ready summary optimized for letter PDF export.",
            task_owner: "Task 6",
        },
        "/telemetry" => RouteMeta {
            kicker: "MOTORSPORT // FASTF1 CORRELATION",
            title: "FASTF1 TELEMETRY OVERLAY",
            summary: "Real Grand Prix GPS telemetry compared against the 60 Hz vehicle model.",
            task_owner: "Task 7",
        },
        "/visit" => RouteMeta {
            kicker: "CAMPUS // ORIENTATION",
            title: "3D CAMPUS FIELD GUIDE",
            summary: "Facility map, guided journeys, and station reference for the 3D campus.",
            task_owner: "Task 6",
        },
        "/work" => RouteMeta {
            kicker: "SYSTEMS // CANONICAL PORTFOLIO",
            title: "CANONICAL SYSTEMS",
            summary: "Documented engineering systems across AI/ML, backend, full-stack, and motorsport.",
            task_owner: "Task 6",
        },
        "/world" => RouteMeta {
            kicker: "INTERACTIVE 3D // BEVY WEBGL2",
            title: "3D ENGINEERING WORLD",
            summary: "Lazily loaded Bevy WebGL2 + Rapier3D voxel proving ground.",
            task_owner: "Task 8 / Task 9",
        },
        p if p.starts_with("/handoff/") => RouteMeta {
            kicker: "HANDOFF // PROJECT PACK",
            title: "PROJECT HANDOFF BRIEF",
            summary: "Project-specific architecture, ownership, and review pack.",
            task_owner: "Task 7",
        },
        p if p.starts_with("/experience/") => RouteMeta {
            kicker: "EXPERIENCE // DETAIL",
            title: "EXPERIENCE DOSSIER",
            summary: "Detailed role scope, deliverables, and linked evidence.",
            task_owner: "Task 6",
        },
        p if p.starts_with("/multiverse/") => RouteMeta {
            kicker: "MULTIVERSE // BRANCH",
            title: "MULTIVERSE SYSTEM BRANCH",
            summary: "Deep engineering view for a multiverse case study.",
            task_owner: "Task 7",
        },
        p if p.starts_with("/proofcast/") => RouteMeta {
            kicker: "PROOFCAST // ROLE TRACK",
            title: "ROLE PROOFCAST",
            summary: "Focused documentary script for the selected engineering role.",
            task_owner: "Task 7",
        },
        p if p.starts_with("/roleforge/defense/") => RouteMeta {
            kicker: "ROLEFORGE // DEFENSE TRACK",
            title: "DEFENSE TRACK ARENA",
            summary: "Track-specific technical claim challenges and verification proofs.",
            task_owner: "Task 7",
        },
        p if p.starts_with("/roleforge/mission/") => RouteMeta {
            kicker: "ROLEFORGE // MISSION",
            title: "ROLEFORGE MISSION",
            summary: "Scoped technical verification scenario.",
            task_owner: "Task 7",
        },
        p if p.starts_with("/roleforge/role/") => RouteMeta {
            kicker: "ROLEFORGE // ROLE PROFILE",
            title: "ROLE EVIDENCE PROFILE",
            summary: "Role-specific skill mapping and supporting project proof.",
            task_owner: "Task 7",
        },
        p if p.starts_with("/sourcecore/") => RouteMeta {
            kicker: "SOURCECORE // CAPSULE",
            title: "SOURCECORE CAPSULE",
            summary: "Pinned executable source capsule and verification digest.",
            task_owner: "Task 7",
        },
        p if p.starts_with("/projects/") || p.starts_with("/work/") => RouteMeta {
            kicker: "SYSTEM // CASE STUDY",
            title: "SYSTEM SPECIFICATION",
            summary: "Architecture overview, engineering trade-offs, and verified metrics.",
            task_owner: "Task 6",
        },
        _ => RouteMeta {
            kicker: "SIGNAL 404 // LOOKUP FAILED",
            title: "SYSTEM NOT FOUND",
            summary: "The requested engineering route does not match any canonical facility.",
            task_owner: "Fallback",
        },
    }
}

#[cfg(target_arch = "wasm32")]
mod world_bridge_js {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(
        inline_js = "export async function loadAndMountWorld(canvasId) { const mod = await import('/static-bridge/world-loader.js'); return await mod.mountFrontierWorld(canvasId); } export function parkWorldCanvas() { if (typeof window.__frontierParkWorldCanvas === 'function') { window.__frontierParkWorldCanvas(); } }"
    )]
    extern "C" {
        #[wasm_bindgen(catch)]
        pub async fn loadAndMountWorld(canvas_id: &str) -> Result<JsValue, JsValue>;
        pub fn parkWorldCanvas();
    }
}

#[component]
pub fn CliPage() -> impl IntoView {
    let navigate = use_navigate();
    let on_nav = Callback::new(move |dest: String| {
        navigate(&dest, Default::default());
    });

    view! {
        <div class="min-h-screen flex flex-col">
            <PortfolioNav />
            <main id="main-content" class="flex-1 max-w-6xl w-full mx-auto px-4 sm:px-6 py-8 space-y-4">
                <header class="space-y-2">
                    <div class="font-pixel text-[10px] text-emerald-400 tracking-widest">
                        "INTERACTIVE SHELL // QUAKE CLI"
                    </div>
                    <h1 class="font-pixel text-xl sm:text-2xl text-white mc-text-shadow">
                        "ENGINEERING CLI SHELL"
                    </h1>
                </header>
                <div class="h-[68vh] min-h-[420px]">
                    <TerminalWindow on_navigate=on_nav />
                </div>
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn WorldPage() -> impl IntoView {
    let (status_text, set_status_text) = signal(String::from("INITIALIZING BEVY WEBGL2 WORLD..."));

    #[cfg(target_arch = "wasm32")]
    {
        Effect::new(move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                match world_bridge_js::loadAndMountWorld("frontier-world-canvas").await {
                    Ok(_) => {
                        let _ = set_status_text
                            .try_set(String::from("3D WORLD ACTIVE (WEBGL2 + RAPIER3D)"));
                    }
                    Err(err) => {
                        let _ = set_status_text.try_set(format!("WORLD MOUNT ERROR: {err:?}"));
                    }
                }
            });
        });

        on_cleanup(move || {
            world_bridge_js::parkWorldCanvas();
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = &set_status_text;

    view! {
        <div class="min-h-screen flex flex-col">
            <PortfolioNav />
            <main id="main-content" class="chrome-shell" data-testid="frontier-world-shell">
                <header class="chrome-toolbar">
                    <a href="/" class="chrome-btn-secondary">"BACK TO CONSOLE"</a>
                    <h1 class="font-pixel text-xs sm:text-sm text-white mc-text-shadow">
                        "3D ENGINEERING WORLD"
                    </h1>
                    <div
                        data-testid="world-mount-status"
                        data-world-ready="false"
                        class="chrome-status"
                    >
                        {move || status_text.get()}
                    </div>
                </header>
                <section class="world-stage">
                    <canvas
                        id="frontier-world-canvas"
                        width="960"
                        height="540"
                        class="world-canvas"
                    ></canvas>
                </section>
            </main>
        </div>
    }
}

#[component]
fn ScaffoldRoutePage(route_key: &'static str) -> impl IntoView {
    let meta = resolve_route_meta(route_key);
    let stats_line = format!(
        "{} systems · {} facilities · route {}",
        SITE_COUNTS.systems, SITE_COUNTS.facilities, route_key
    );

    view! {
        <div class="min-h-screen flex flex-col">
            <PortfolioNav />
            <main id="main-content" class="flex-1 max-w-5xl w-full mx-auto px-4 sm:px-6 py-10 space-y-6">
                <VoxelPanel
                    material=VoxelPanelMaterial::Standard
                    title=meta.kicker
                    title_lamp=VoxelLampTone::Cyan
                >
                    <div class="space-y-4">
                        <VoxelBadge tone=VoxelBadgeTone::Gold>
                            {format!("SCAFFOLD // {}", meta.task_owner)}
                        </VoxelBadge>
                        <h1 class="font-pixel text-lg sm:text-2xl text-white mc-text-shadow leading-snug">
                            {meta.title}
                        </h1>
                        <p class="font-mono text-sm text-zinc-300 leading-relaxed">
                            {meta.summary}
                        </p>
                        <VoxelDataScreen>
                            <div class="text-cyan-300">{SITE_IDENTITY.title}</div>
                            <div class="text-zinc-400">{stats_line}</div>
                        </VoxelDataScreen>
                        <div class="flex flex-wrap gap-3 pt-2">
                            <VoxelButton variant=VoxelButtonVariant::Stone href="/">
                                "HOME CONSOLE"
                            </VoxelButton>
                            <VoxelButton variant=VoxelButtonVariant::Cyan href="/work">
                                "SYSTEMS INDEX"
                            </VoxelButton>
                            <VoxelButton variant=VoxelButtonVariant::Gold href="/world">
                                "3D WORLD"
                            </VoxelButton>
                        </div>
                    </div>
                </VoxelPanel>
            </main>
            <PortfolioFooter />
        </div>
    }
}

#[component]
pub fn FrontierRoutes() -> impl IntoView {
    view! {
        <Routes fallback=|| view! { <NotFoundPage /> }>
            <Route path=path!("/") view=HomePage />
            <Route path=path!("/about") view=AboutPage />
            <Route path=path!("/avatar") view=|| view! { <ScaffoldRoutePage route_key="/avatar" /> } />
            <Route path=path!("/chaos") view=|| view! { <ScaffoldRoutePage route_key="/chaos" /> } />
            <Route path=path!("/cli") view=CliPage />
            <Route path=path!("/contact") view=ContactPage />
            <Route path=path!("/dossier") view=DossierPage />
            <Route path=path!("/engineering") view=|| view! { <ScaffoldRoutePage route_key="/engineering" /> } />
            <Route path=path!("/engineering/history") view=|| view! { <ScaffoldRoutePage route_key="/engineering/history" /> } />
            <Route path=path!("/engineering/lab") view=|| view! { <ScaffoldRoutePage route_key="/engineering/lab" /> } />
            <Route path=path!("/engineering/xray") view=|| view! { <ScaffoldRoutePage route_key="/engineering/xray" /> } />
            <Route path=path!("/experience") view=ExperiencePage />
            <Route path=path!("/experience/:slug/evidence") view=ExperienceEvidencePage />
            <Route path=path!("/experience/:slug") view=ExperienceDetailPage />
            <Route path=path!("/forge") view=|| view! { <ScaffoldRoutePage route_key="/forge" /> } />
            <Route path=path!("/garage") view=|| view! { <ScaffoldRoutePage route_key="/garage" /> } />
            <Route path=path!("/handoff") view=|| view! { <ScaffoldRoutePage route_key="/handoff" /> } />
            <Route path=path!("/handoff/decisions") view=|| view! { <ScaffoldRoutePage route_key="/handoff/decisions" /> } />
            <Route path=path!("/handoff/feedback") view=|| view! { <ScaffoldRoutePage route_key="/handoff/feedback" /> } />
            <Route path=path!("/handoff/ownership") view=|| view! { <ScaffoldRoutePage route_key="/handoff/ownership" /> } />
            <Route path=path!("/handoff/reviews") view=|| view! { <ScaffoldRoutePage route_key="/handoff/reviews" /> } />
            <Route path=path!("/handoff/tasks") view=|| view! { <ScaffoldRoutePage route_key="/handoff/tasks" /> } />
            <Route path=path!("/handoff/walkthroughs") view=|| view! { <ScaffoldRoutePage route_key="/handoff/walkthroughs" /> } />
            <Route path=path!("/handoff/:project") view=|| view! { <ScaffoldRoutePage route_key="/handoff/:project" /> } />
            <Route path=path!("/multiverse") view=|| view! { <ScaffoldRoutePage route_key="/multiverse" /> } />
            <Route path=path!("/multiverse/:slug/engineering") view=|| view! { <ScaffoldRoutePage route_key="/multiverse/:slug/engineering" /> } />
            <Route path=path!("/multiverse/:slug") view=|| view! { <ScaffoldRoutePage route_key="/multiverse/:slug" /> } />
            <Route path=path!("/observatory") view=|| view! { <ScaffoldRoutePage route_key="/observatory" /> } />
            <Route path=path!("/profile") view=ProfilePage />
            <Route path=path!("/projects") view=WorkPage />
            <Route path=path!("/projects/:slug") view=WorkDetailPage />
            <Route path=path!("/proofcast") view=|| view! { <ScaffoldRoutePage route_key="/proofcast" /> } />
            <Route path=path!("/proofcast/:role") view=|| view! { <ScaffoldRoutePage route_key="/proofcast/:role" /> } />
            <Route path=path!("/recruiter") view=RecruiterPage />
            <Route path=path!("/roleforge") view=|| view! { <ScaffoldRoutePage route_key="/roleforge" /> } />
            <Route path=path!("/roleforge/defense") view=|| view! { <ScaffoldRoutePage route_key="/roleforge/defense" /> } />
            <Route path=path!("/roleforge/defense/:track") view=|| view! { <ScaffoldRoutePage route_key="/roleforge/defense/:track" /> } />
            <Route path=path!("/roleforge/mission/:id") view=|| view! { <ScaffoldRoutePage route_key="/roleforge/mission/:id" /> } />
            <Route path=path!("/roleforge/passport") view=|| view! { <ScaffoldRoutePage route_key="/roleforge/passport" /> } />
            <Route path=path!("/roleforge/review") view=|| view! { <ScaffoldRoutePage route_key="/roleforge/review" /> } />
            <Route path=path!("/roleforge/role/:slug") view=|| view! { <ScaffoldRoutePage route_key="/roleforge/role/:slug" /> } />
            <Route path=path!("/silicon") view=|| view! { <ScaffoldRoutePage route_key="/silicon" /> } />
            <Route path=path!("/sourcecore") view=|| view! { <ScaffoldRoutePage route_key="/sourcecore" /> } />
            <Route path=path!("/sourcecore/:capsule") view=|| view! { <ScaffoldRoutePage route_key="/sourcecore/:capsule" /> } />
            <Route path=path!("/strategy") view=|| view! { <ScaffoldRoutePage route_key="/strategy" /> } />
            <Route path=path!("/summary") view=SummaryPage />
            <Route path=path!("/telemetry") view=|| view! { <ScaffoldRoutePage route_key="/telemetry" /> } />
            <Route path=path!("/visit") view=VisitPage />
            <Route path=path!("/work") view=WorkPage />
            <Route path=path!("/work/:slug") view=WorkDetailPage />
            <Route path=path!("/world") view=WorldPage />
        </Routes>
    }
}
