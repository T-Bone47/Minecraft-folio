use crate::components::cli_modal::TerminalWindow;
use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelButton, VoxelButtonVariant, VoxelCard, VoxelDataScreen,
    VoxelLampTone, VoxelMaterial, VoxelPanel, VoxelPanelMaterial,
};
use frontier_data::{SITE_COUNTS, SITE_IDENTITY, SITE_IDENTITY_DATA};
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
            summary: "Nine documented engineering systems across AI/ML, backend, full-stack, and motorsport.",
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
pub fn HomePage() -> impl IntoView {
    view! {
        <div class="min-h-screen flex flex-col">
            <PortfolioNav />
            <HomePageBody />
        </div>
    }
}

#[component]
pub fn HomePageBody() -> impl IntoView {
    let identity = &*SITE_IDENTITY_DATA;
    let banner = frontier_core::summary_banner();

    view! {
        <>
            <RedstoneStatusBar
                status="SYSTEM BOOT: OK"
                badge_text="RUST/WASM SHELL"
                badge_label="VERIFIED & LIVE"
                badge_href="/work"
            />
            <main
                id="main-content"
                class="flex-1 max-w-6xl w-full mx-auto px-4 sm:px-6 py-8 sm:py-12 space-y-8"
                data-testid="frontier-shell"
            >
                <VoxelPanel
                    material=VoxelPanelMaterial::Iron
                    title="CHROME ERA INDUSTRIAL COMMAND CONSOLE"
                    title_lamp=VoxelLampTone::Emerald
                >
                    <div class="space-y-5">
                        <div class="flex flex-wrap items-center gap-2">
                            <VoxelBadge tone=VoxelBadgeTone::Emerald>"WASM SHELL ACTIVE"</VoxelBadge>
                            <VoxelBadge tone=VoxelBadgeTone::Cyan>{format!("{} SYSTEMS", SITE_COUNTS.systems)}</VoxelBadge>
                            <VoxelBadge tone=VoxelBadgeTone::Gold>{format!("{} FACILITIES", SITE_COUNTS.facilities)}</VoxelBadge>
                        </div>

                        <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow leading-snug">
                            {SITE_IDENTITY.title}
                        </h1>

                        <p class="font-mono text-sm sm:text-base text-zinc-300 leading-relaxed max-w-3xl">
                            {identity.supporting_statement.clone()}
                        </p>

                        <VoxelDataScreen>
                            <div class="text-emerald-300">{banner}</div>
                            <div class="text-zinc-400 mt-1">
                                "Press ` or ~ anywhere to toggle the Quake Engineering Shell."
                            </div>
                        </VoxelDataScreen>

                        <div class="flex flex-wrap items-center gap-3 pt-1">
                            <VoxelButton variant=VoxelButtonVariant::Gold href="/world">
                                "ENTER 3D WORLD"
                            </VoxelButton>
                            <VoxelButton variant=VoxelButtonVariant::Emerald href="/recruiter">
                                "RECRUITER BRIEFING"
                            </VoxelButton>
                            <VoxelButton variant=VoxelButtonVariant::Cyan href="/work">
                                "VIEW SYSTEMS"
                            </VoxelButton>
                            <VoxelButton variant=VoxelButtonVariant::Stone href="/cli">
                                "OPEN CLI SHELL"
                            </VoxelButton>
                        </div>
                    </div>
                </VoxelPanel>

                <section class="space-y-4">
                    <h2 class="font-pixel text-sm sm:text-base text-white mc-text-shadow tracking-wider">
                        "PRIMARY ENGINEERING DECKS"
                    </h2>
                    <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
                        <VoxelCard material=VoxelMaterial::Carbon>
                            <div class="space-y-2">
                                <VoxelBadge tone=VoxelBadgeTone::Cyan>"SIMULATION"</VoxelBadge>
                                <h3 class="font-pixel text-xs text-white mc-text-shadow">"MOTORSPORT LABS"</h3>
                                <p class="font-mono text-xs text-zinc-300 leading-relaxed">
                                    "F1 garage setup, FastF1 telemetry correlation, and 53-lap Monte Carlo pit strategy."
                                </p>
                                <a href="/garage" class="inline-block pt-1 font-pixel text-[10px] text-cyan-300 hover:text-white">
                                    "LAUNCH GARAGE ->"
                                </a>
                            </div>
                        </VoxelCard>

                        <VoxelCard material=VoxelMaterial::Deepslate>
                            <div class="space-y-2">
                                <VoxelBadge tone=VoxelBadgeTone::Redstone>"DEFENSE"</VoxelBadge>
                                <h3 class="font-pixel text-xs text-white mc-text-shadow">"SYSTEMS & SILICON"</h3>
                                <p class="font-mono text-xs text-zinc-300 leading-relaxed">
                                    "Chaos fault injection, bounded-memory proofs, and Redstone-to-Silicon logic gates."
                                </p>
                                <a href="/chaos" class="inline-block pt-1 font-pixel text-[10px] text-red-300 hover:text-white">
                                    "OPEN CHAOS LAB ->"
                                </a>
                            </div>
                        </VoxelCard>

                        <VoxelCard material=VoxelMaterial::Blueprint>
                            <div class="space-y-2">
                                <VoxelBadge tone=VoxelBadgeTone::Gold>"EVIDENCE"</VoxelBadge>
                                <h3 class="font-pixel text-xs text-white mc-text-shadow">"ROLEFORGE & DOSSIER"</h3>
                                <p class="font-mono text-xs text-zinc-300 leading-relaxed">
                                    "Hiring committee briefs, role-tailored proof mapping, and verified PDF resumes."
                                </p>
                                <a href="/roleforge" class="inline-block pt-1 font-pixel text-[10px] text-amber-300 hover:text-white">
                                    "COMPILE PROOF ->"
                                </a>
                            </div>
                        </VoxelCard>
                    </div>
                </section>
            </main>
            <PortfolioFooter />
        </>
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
pub fn NotFoundPage() -> impl IntoView {
    let email_href = format!("mailto:{}", SITE_IDENTITY_DATA.social.email);

    view! {
        <div class="min-h-screen flex flex-col bg-transparent text-[#f4f4f5]">
            <PortfolioNav />
            <main
                id="main-content"
                class="flex-1 flex items-center justify-center px-4 py-16"
            >
                <div class="mc-gui-box max-w-2xl w-full p-8 sm:p-12 text-center space-y-6">
                    <div class="font-pixel text-[10px] uppercase tracking-widest text-[#ff8000]">
                        "Signal 404 // Lookup Failed"
                    </div>
                    <h1 class="font-pixel text-2xl sm:text-4xl text-white mc-text-shadow leading-tight">
                        "SYSTEM NOT FOUND"
                    </h1>
                    <p class="text-sm font-mono text-zinc-300 leading-relaxed">
                        "The requested engineering system could not be located. The block coordinates in the request do not correspond to anything built in this world."
                    </p>
                    <div class="mc-slot-box p-4 font-mono text-[11px] text-zinc-400 text-left space-y-1.5">
                        <div>"> RESOLVING ROUTE..."</div>
                        <div class="text-red-400">"> ERROR: no matching facility"</div>
                        <div>"> FALLBACK: engineering world index"</div>
                    </div>
                    <div class="flex flex-col sm:flex-row items-center justify-center gap-3 pt-2">
                        <a href="/world" class="mc-btn-gold px-5 py-3 text-xs">
                            "RETURN TO WORLD"
                        </a>
                        <a href="/work" class="mc-btn-stone px-4 py-3 text-xs">
                            "ENGINEERING INDEX"
                        </a>
                        <a href=email_href class="mc-btn-emerald px-4 py-3 text-xs">
                            "EMAIL ASISH"
                        </a>
                    </div>
                </div>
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
            <Route path=path!("/about") view=|| view! { <ScaffoldRoutePage route_key="/about" /> } />
            <Route path=path!("/avatar") view=|| view! { <ScaffoldRoutePage route_key="/avatar" /> } />
            <Route path=path!("/chaos") view=|| view! { <ScaffoldRoutePage route_key="/chaos" /> } />
            <Route path=path!("/cli") view=CliPage />
            <Route path=path!("/contact") view=|| view! { <ScaffoldRoutePage route_key="/contact" /> } />
            <Route path=path!("/dossier") view=|| view! { <ScaffoldRoutePage route_key="/dossier" /> } />
            <Route path=path!("/engineering") view=|| view! { <ScaffoldRoutePage route_key="/engineering" /> } />
            <Route path=path!("/engineering/history") view=|| view! { <ScaffoldRoutePage route_key="/engineering/history" /> } />
            <Route path=path!("/engineering/lab") view=|| view! { <ScaffoldRoutePage route_key="/engineering/lab" /> } />
            <Route path=path!("/engineering/xray") view=|| view! { <ScaffoldRoutePage route_key="/engineering/xray" /> } />
            <Route path=path!("/experience") view=|| view! { <ScaffoldRoutePage route_key="/experience" /> } />
            <Route path=path!("/experience/:slug/evidence") view=|| view! { <ScaffoldRoutePage route_key="/experience/:slug/evidence" /> } />
            <Route path=path!("/experience/:slug") view=|| view! { <ScaffoldRoutePage route_key="/experience/:slug" /> } />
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
            <Route path=path!("/profile") view=|| view! { <ScaffoldRoutePage route_key="/profile" /> } />
            <Route path=path!("/projects") view=|| view! { <ScaffoldRoutePage route_key="/projects" /> } />
            <Route path=path!("/projects/:slug") view=|| view! { <ScaffoldRoutePage route_key="/projects/:slug" /> } />
            <Route path=path!("/proofcast") view=|| view! { <ScaffoldRoutePage route_key="/proofcast" /> } />
            <Route path=path!("/proofcast/:role") view=|| view! { <ScaffoldRoutePage route_key="/proofcast/:role" /> } />
            <Route path=path!("/recruiter") view=|| view! { <ScaffoldRoutePage route_key="/recruiter" /> } />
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
            <Route path=path!("/summary") view=|| view! { <ScaffoldRoutePage route_key="/summary" /> } />
            <Route path=path!("/telemetry") view=|| view! { <ScaffoldRoutePage route_key="/telemetry" /> } />
            <Route path=path!("/visit") view=|| view! { <ScaffoldRoutePage route_key="/visit" /> } />
            <Route path=path!("/work") view=|| view! { <ScaffoldRoutePage route_key="/work" /> } />
            <Route path=path!("/work/:slug") view=|| view! { <ScaffoldRoutePage route_key="/work/:slug" /> } />
            <Route path=path!("/world") view=WorldPage />
        </Routes>
    }
}
