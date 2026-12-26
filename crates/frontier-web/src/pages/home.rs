use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    IconArrowUpRight, IconBox, IconChevronRight, IconFileText, IconMail, IconSparkles,
    IconTerminal, VoxelBadge, VoxelBadgeSize, VoxelBadgeTone, VoxelCard, VoxelLampTone,
    VoxelMaterial, VoxelPanel, VoxelPanelMaterial, VoxelStatusLamp,
};
use frontier_data::{
    EDUCATION, EXPERIENCE, PROJECTS, ProjectStatus, ROLE_RESUMES, SITE_ASSETS, SITE_COUNTS,
    SITE_IDENTITY_DATA,
};
use leptos::prelude::*;

const TECHNICAL_ARSENAL: &[(&str, &[&str])] = &[
    (
        "LANGUAGES",
        &[
            "Python 3.12",
            "TypeScript",
            "MATLAB",
            "C#",
            "SQL",
            "HTML5 / CSS",
        ],
    ),
    (
        "SYSTEMS & BACKEND",
        &[
            "FastAPI",
            "Next.js",
            "React",
            "WebSockets",
            "UDP Sockets",
            "Docker",
        ],
    ),
    (
        "DATA & TIME-SERIES",
        &[
            "TimescaleDB",
            "PostgreSQL",
            "SQLite",
            "SQLAlchemy",
            "Pandas",
            "NumPy",
            "FastF1",
            "OpenF1",
        ],
    ),
    (
        "AI & MACHINE LEARNING",
        &[
            "Scikit-learn",
            "XGBoost",
            "LLM Integration",
            "Vosk Offline STT",
            "PCA Embeddings",
            "Time-Series",
        ],
    ),
    (
        "MOTORSPORT & SIMULATION",
        &[
            "Vehicle Dynamics",
            "Quasi-Steady Solver",
            "Friction Circle",
            "Telemetry Pipeline",
            "Tyre Degradation",
        ],
    ),
    (
        "3D & GRAPHICS",
        &[
            "Three.js",
            "React Three Fiber",
            "Unity 6",
            "Voxel Engine Architecture",
        ],
    ),
];

const ENGINEERING_DOMAINS: &[(&str, &str)] = &[
    (
        "MOTORSPORT SOFTWARE",
        "Telemetry pipelines, UDP packet acquisition, and live track timing architectures.",
    ),
    (
        "TELEMETRY SYSTEMS",
        "Provider-agnostic event normalisation and sub-millisecond stream processing.",
    ),
    (
        "RACE STRATEGY",
        "Pit window delta solvers, tyre degradation curves, and undercut/overcut modeling.",
    ),
    (
        "NUMERICAL SIMULATION",
        "Quasi-steady-state vehicle lap solvers and energy conservation algorithms.",
    ),
    (
        "VEHICLE PERFORMANCE",
        "Aerodynamic downforce mapping, friction-circle limits, and apex corner velocity.",
    ),
    (
        "AI / MACHINE LEARNING",
        "Applied representation learning, time-series forecasting, and voice intelligence.",
    ),
    (
        "DATA ENGINEERING",
        "High-frequency time-series schemas, TimescaleDB hyper-tables, and data integrity.",
    ),
    (
        "BACKEND ARCHITECTURE",
        "Asynchronous microservices, WebSocket pub/sub engines, and Docker containerization.",
    ),
    (
        "REAL-TIME SYSTEMS",
        "Low-latency packet decoding, zero-allocation event loops, and concurrency.",
    ),
    (
        "SOFTWARE DESIGN",
        "Clean boundary decoupling, canonical event abstractions, and domain modularity.",
    ),
    (
        "TESTING & VALIDATION",
        "Deterministic session replay fixtures, Pytest suites, and benchmark audits.",
    ),
];

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-[#f4f4f5] font-sans selection:bg-[#ff8000] selection:text-black">
            <PortfolioNav />
            <HomePageBody />
        </div>
    }
}

#[component]
pub fn HomePageBody() -> impl IntoView {
    let identity = &*SITE_IDENTITY_DATA;
    let education = &*EDUCATION;
    let email_href = format!("mailto:{}", identity.social.email);
    let systems_badge = format!("{} SYSTEMS", SITE_COUNTS.systems);
    let facilities_label = format!("{} INTERACTIVE FACILITIES", SITE_COUNTS.facilities);
    let explore_label = format!("EXPLORE ALL {} SYSTEMS", PROJECTS.len());
    let resume_href = SITE_ASSETS.resume_pdf.to_string();

    view! {
        <>
            <RedstoneStatusBar
                status="SYSTEM BOOT: OK"
                location="TRICHY, INDIA [10.7905° N, 78.7047° E]"
                badge_text="ENGINEERING PROOF"
                badge_label="VERIFIED & LIVE"
                badge_href="/work"
            />

            <main
                id="main-content"
                class="flex-1 max-w-6xl 2xl:max-w-7xl w-full mx-auto px-4 sm:px-6 py-8 sm:py-12 space-y-14 sm:space-y-20"
                data-testid="frontier-shell"
            >
                // Hero Section
                <section class="grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
                    <div class="lg:col-span-7 space-y-4">
                        <div class="flex flex-wrap items-center gap-2">
                            <VoxelBadge tone=VoxelBadgeTone::Emerald>"RUST/WASM SHELL ACTIVE"</VoxelBadge>
                            <VoxelBadge tone=VoxelBadgeTone::Cyan>{systems_badge}</VoxelBadge>
                        </div>

                        <div>
                            <h1 class="font-pixel text-[15px] min-[360px]:text-lg sm:text-2xl md:text-3xl lg:text-[32px] xl:text-[38px] text-white mc-text-shadow uppercase tracking-tight leading-tight drop-shadow-[3px_3px_0_#000000]">
                                {identity.name.replace("OLIVER M", "OLIVER\u{00A0}M")}
                            </h1>
                            <div class="font-pixel text-[11px] sm:text-xs text-[#00d2be] mc-text-shadow tracking-wide mt-3 uppercase flex flex-wrap items-center gap-2">
                                <span>"AI / ML ENGINEER"</span>
                                <span class="text-zinc-500">"•"</span>
                                <span>"SOFTWARE ENGINEER"</span>
                            </div>
                        </div>

                        <p class="text-xs sm:text-sm text-zinc-300 font-mono leading-relaxed max-w-xl bg-black/40 p-3.5 border-l-2 border-[#ff8000] shadow-sm">
                            {format!(
                                "{} Applied machine learning and retrieval systems, Python and TypeScript APIs, and real-time telemetry pipelines. Motorsport software is the domain edge.",
                                identity.supporting_statement
                            )}
                        </p>

                        <div class="space-y-3 pt-1">
                            <div class="flex flex-wrap items-center gap-2.5">
                                <a
                                    href="/world"
                                    class="voxel-btn voxel-btn-gold h-10 px-5 text-xs flex items-center gap-2 shadow-[0_0_16px_rgba(255,128,0,0.4)] shrink-0 whitespace-nowrap"
                                >
                                    <IconBox class="w-4 h-4 text-white shrink-0" />
                                    <span>"ENTER 3D WORLD"</span>
                                    <IconArrowUpRight class="w-3.5 h-3.5" />
                                </a>
                                <a
                                    href="/work"
                                    class="voxel-btn h-10 px-4 text-xs flex items-center gap-2 shrink-0 whitespace-nowrap text-yellow-300 hover:text-white"
                                >
                                    <span>"CANONICAL SYSTEMS"</span>
                                </a>
                                <a
                                    href="/recruiter"
                                    class="voxel-btn voxel-btn-emerald h-10 px-4 text-xs flex items-center gap-2 shrink-0 whitespace-nowrap"
                                >
                                    <IconSparkles class="w-3.5 h-3.5 text-emerald-200 shrink-0" />
                                    <span>"RECRUITER PASS (30s)"</span>
                                </a>
                            </div>

                            <div class="flex flex-wrap items-center gap-2 pt-2 border-t border-zinc-800/80">
                                <span class="font-pixel text-[10px] text-zinc-400 uppercase tracking-wider mr-1 shrink-0">
                                    "RESUMES (PDF):"
                                </span>
                                <a
                                    href=resume_href
                                    download="Asish_Oliver_M_Resume.pdf"
                                    class="voxel-btn voxel-btn-cyan h-8 px-3 text-[10px] font-pixel flex items-center gap-1.5 shrink-0 whitespace-nowrap"
                                    title="Download Asish Oliver M Resume (PDF)"
                                >
                                    <IconFileText class="w-3 h-3 text-sky-200 shrink-0" />
                                    <span>"FULL RESUME"</span>
                                </a>
                                {ROLE_RESUMES
                                    .iter()
                                    .map(|resume| {
                                        view! {
                                            <a
                                                href=resume.pdf_href.clone()
                                                download=resume.file_name.clone()
                                                class="voxel-btn h-8 px-2.5 text-[10px] font-pixel flex items-center gap-1.5 text-sky-200 hover:text-white shrink-0 whitespace-nowrap"
                                                title=format!("Download {} (PDF)", resume.short_label)
                                            >
                                                <IconFileText class="w-3 h-3 text-sky-400 shrink-0" />
                                                <span>{resume.short_label.clone()}</span>
                                            </a>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                    </div>

                    // Hero Right: Playable Engineering Console
                    <VoxelPanel
                        material=VoxelPanelMaterial::DarkIron
                        title="PLAYABLE ENGINEERING"
                        title_lamp=VoxelLampTone::Cyan
                        class="lg:col-span-5 shadow-2xl"
                    >
                        <div class="space-y-4 font-mono">
                            <div class="flex items-center justify-between border-b-2 border-zinc-800/80 pb-2.5">
                                <span class="font-pixel text-[10px] text-yellow-400 mc-text-shadow">
                                    "LOCAL SIMULATIONS"
                                </span>
                                <VoxelBadge tone=VoxelBadgeTone::Emerald size=VoxelBadgeSize::Sm>
                                    "60 HZ LIVE"
                                </VoxelBadge>
                            </div>

                            <div class="grid grid-cols-1 min-[320px]:grid-cols-2 gap-3 bg-[#121214] border border-[#27272a] p-3 shadow-inner">
                                <div class="min-w-0">
                                    <div class="text-[9px] font-pixel text-zinc-400 uppercase">"PHYSICS ENGINE"</div>
                                    <div class="font-pixel text-sm min-[360px]:text-base sm:text-lg text-sky-400 mc-text-shadow mt-1">"60 HZ"</div>
                                    <div class="text-[10px] text-zinc-500 font-mono mt-0.5">"Quasi-steady solver"</div>
                                </div>
                                <div class="min-w-0">
                                    <div class="text-[9px] font-pixel text-zinc-400 uppercase">"EXPERIENCES"</div>
                                    <div class="font-pixel text-xs min-[360px]:text-sm sm:text-lg text-white mc-text-shadow mt-1">"3 PLAYABLE"</div>
                                    <div class="text-[10px] text-zinc-500 font-mono mt-0.5">"Motorsport · ML · Telemetry"</div>
                                </div>
                            </div>

                            <div class="space-y-2 text-xs font-mono">
                                <div class="flex items-start gap-2.5 p-2 bg-black/40 border border-zinc-800/80">
                                    <VoxelStatusLamp tone=VoxelLampTone::Amber class="mt-1" />
                                    <div>
                                        <div class="font-pixel text-[9px] text-white mc-text-shadow">"4-Checkpoint Lap Simulator"</div>
                                        <div class="text-[11px] text-zinc-400">"Timed circuit run, friction-circle limits, recorded replay"</div>
                                    </div>
                                </div>
                                <div class="flex items-start gap-2.5 p-2 bg-black/40 border border-zinc-800/80">
                                    <VoxelStatusLamp tone=VoxelLampTone::Emerald class="mt-1" />
                                    <div>
                                        <div class="font-pixel text-[9px] text-white mc-text-shadow">"7 Pipeline Fault Diagnostics"</div>
                                        <div class="text-[11px] text-zinc-400">"Stream desync, CRC errors, live packet recovery"</div>
                                    </div>
                                </div>
                                <div class="flex items-start gap-2.5 p-2 bg-black/40 border border-zinc-800/80">
                                    <VoxelStatusLamp tone=VoxelLampTone::Cyan class="mt-1" />
                                    <div>
                                        <div class="font-pixel text-[9px] text-white mc-text-shadow">"Held-Out ML Evaluation"</div>
                                        <div class="text-[11px] text-zinc-400">"Deterministic player scoring & offline speech parsing"</div>
                                    </div>
                                </div>
                            </div>

                            <div class="pt-2 border-t border-zinc-800 space-y-2.5 text-[10px]">
                                <div class="flex flex-wrap gap-1.5">
                                    <a
                                        href="/proofcast"
                                        class="voxel-btn flex-1 min-w-[88px] h-8 px-1.5 text-[9px] font-pixel flex items-center justify-center text-center text-amber-300 hover:text-white whitespace-nowrap"
                                    >
                                        "PROOFCAST"
                                    </a>
                                    <a
                                        href="/forge"
                                        class="voxel-btn flex-1 min-w-[88px] h-8 px-1.5 text-[9px] font-pixel flex items-center justify-center text-center text-emerald-300 hover:text-white whitespace-nowrap"
                                    >
                                        "FORGE"
                                    </a>
                                    <a
                                        href="/observatory"
                                        class="voxel-btn flex-1 min-w-[88px] h-8 px-1.5 text-[9px] font-pixel flex items-center justify-center text-center text-sky-300 hover:text-white whitespace-nowrap"
                                    >
                                        "LIVE PULSE"
                                    </a>
                                </div>
                                <div class="flex items-center justify-between gap-2">
                                    <span class="text-zinc-400 font-mono">{facilities_label}</span>
                                    <a href="/world" class="text-[#ff8000] hover:text-white font-pixel text-[9px] flex items-center gap-1 mc-text-shadow transition-colors shrink-0">
                                        <span>"LAUNCH 3D WORLD"</span>
                                        <IconChevronRight class="w-3.5 h-3.5" />
                                    </a>
                                </div>
                            </div>
                        </div>
                    </VoxelPanel>
                </section>

                // Engineering Statement
                <section class="mc-sign p-6 sm:p-8 shadow-[0_6px_0_#000000]">
                    <div class="font-pixel text-[11px] uppercase tracking-wider text-yellow-300 mc-text-shadow-gold mb-2 flex items-center gap-2">
                        <IconTerminal class="w-4 h-4 text-amber-400" />
                        <span>"ENGINEERING STATEMENT"</span>
                    </div>
                    <blockquote class="text-sm sm:text-base text-[#f5eedc] font-mono leading-relaxed italic mb-3">
                        "\"In competitive motorsport and intelligent systems, advantage is not created by accumulating more data—it is created by establishing mathematical guarantees and extracting decisive actions from noisy streams before the car exits the next apex.\""
                    </blockquote>
                    <div class="text-amber-200/80 font-pixel text-[9px] mc-text-shadow-gold">
                        "— Asish Oliver M // Motorsport Software & AI Systems Engineer"
                    </div>
                </section>

                // Selected Engineering Work (all canonical projects)
                <section class="space-y-6">
                    <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2 border-b-4 border-[#121214] pb-3">
                        <div>
                            <div class="font-pixel text-[10px] uppercase tracking-wider text-[#ff8000] mc-text-shadow">
                                "CANONICAL ENGINEERING SYSTEMS"
                            </div>
                            <h2 class="font-pixel text-xl sm:text-2xl text-white mc-text-shadow mt-1">
                                "Selected Engineering Work"
                            </h2>
                        </div>
                        <a
                            href="/work"
                            class="font-pixel text-[10px] text-yellow-400 hover:text-white flex items-center gap-1 mc-text-shadow self-start sm:self-auto"
                        >
                            <span>{explore_label}</span>
                            <IconChevronRight class="w-3.5 h-3.5" />
                        </a>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                        {PROJECTS
                            .iter()
                            .map(|proj| {
                                let tone = match proj.status {
                                    ProjectStatus::Completed | ProjectStatus::Active => VoxelBadgeTone::Emerald,
                                    _ => VoxelBadgeTone::Amber,
                                };
                                let detail_href = format!("/work/{}", proj.slug);
                                let metrics = proj.metrics.clone().unwrap_or_default();
                                view! {
                                    <VoxelCard
                                        material=VoxelMaterial::DarkIron
                                        class="p-6 sm:p-7 flex flex-col justify-between hover:border-[#ff8000] transition-all group"
                                    >
                                        <div class="space-y-3">
                                            <div class="flex flex-wrap items-center justify-between text-xs font-mono border-b border-zinc-800 pb-2 gap-2">
                                                <span class="font-pixel text-[10px] text-[#ff8000] mc-text-shadow min-w-0 leading-snug">
                                                    {format!("SYSTEM SPEC // {}", proj.facility)}
                                                </span>
                                                <VoxelBadge tone=tone size=VoxelBadgeSize::Sm>
                                                    {super::status_label(proj.status)}
                                                </VoxelBadge>
                                            </div>

                                            <h3 class="font-pixel text-base sm:text-lg text-white group-hover:text-yellow-300 mc-text-shadow transition-colors">
                                                {proj.title.clone()}
                                            </h3>

                                            {proj.is_game.unwrap_or(false).then(|| {
                                                view! {
                                                    <div class="text-[10px] font-pixel text-amber-300 bg-amber-950/80 px-2 py-0.5 border border-amber-700 mc-text-shadow inline-block">
                                                        "F1 STRATEGY SIMULATION GAME [GAME — IN DEV]"
                                                    </div>
                                                }
                                            })}

                                            <div class="text-xs font-mono text-[#00d2be] font-bold">
                                                {proj.tagline.clone()}
                                            </div>

                                            <p class="text-xs text-zinc-300 font-mono leading-relaxed">
                                                {proj.description.clone()}
                                            </p>

                                            {(!metrics.is_empty()).then(|| {
                                                view! {
                                                    <div class="mc-slot-box p-3 grid grid-cols-2 gap-2.5 font-mono my-2 shadow-inner">
                                                        {metrics
                                                            .into_iter()
                                                            .take(4)
                                                            .map(|m| {
                                                                view! {
                                                                    <div>
                                                                        <div class="font-pixel text-xs text-white mc-text-shadow">{m.value}</div>
                                                                        <div class="text-[10px] text-zinc-400 uppercase mt-0.5">{m.label}</div>
                                                                    </div>
                                                                }
                                                            })
                                                            .collect_view()}
                                                    </div>
                                                }
                                            })}

                                            <div class="flex flex-wrap gap-1.5 pt-1">
                                                {proj
                                                    .technologies
                                                    .iter()
                                                    .take(6)
                                                    .map(|tech| {
                                                        view! {
                                                            <span class="mc-slot-box px-2.5 py-1 text-[10px] font-mono text-zinc-200 border border-zinc-800">
                                                                {tech.clone()}
                                                            </span>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>

                                        <a
                                            href=detail_href
                                            class="voxel-btn mt-5 w-full py-2.5 px-3 flex items-center justify-between text-yellow-300 hover:text-white text-xs"
                                        >
                                            <span>"INSPECT 10-STEP CASE STUDY"</span>
                                            <IconChevronRight class="w-3.5 h-3.5" />
                                        </a>
                                    </VoxelCard>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>

                // Engineering Disciplines & Domains
                <section class="space-y-6">
                    <div class="border-b-4 border-[#121214] pb-3">
                        <div class="font-pixel text-[10px] uppercase tracking-wider text-[#3b82f6] mc-text-shadow">
                            "CAPABILITY SPECIFICATION"
                        </div>
                        <h2 class="font-pixel text-xl sm:text-2xl text-white mc-text-shadow mt-1">
                            "Engineering Disciplines & Domains"
                        </h2>
                    </div>

                    <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3.5">
                        {ENGINEERING_DOMAINS
                            .iter()
                            .map(|(name, desc)| {
                                view! {
                                    <VoxelCard material=VoxelMaterial::Deepslate class="p-4 hover:border-[#3b82f6] transition-colors">
                                        <div class="font-pixel text-[10px] text-yellow-300 mc-text-shadow mb-1 flex items-center gap-2">
                                            <span class="w-2 h-2 bg-[#3b82f6] border border-white/40" aria-hidden="true"></span>
                                            <span>{*name}</span>
                                        </div>
                                        <p class="text-[11px] font-mono text-zinc-300 leading-relaxed">{*desc}</p>
                                    </VoxelCard>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>

                // Applied Machine Learning
                <VoxelPanel
                    material=VoxelPanelMaterial::Carbon
                    title="APPLIED MACHINE LEARNING"
                    title_lamp=VoxelLampTone::Emerald
                >
                    <div class="space-y-6 p-1 sm:p-3">
                        <div>
                            <div class="font-pixel text-[10px] uppercase text-emerald-400 mc-text-shadow mb-1">
                                "EMPIRICAL DISCOVERY"
                            </div>
                            <h2 class="font-pixel text-lg sm:text-xl text-white mc-text-shadow">
                                "Applied Intelligence vs Buzzwords"
                            </h2>
                            <p class="text-xs text-zinc-300 font-mono mt-2 leading-relaxed max-w-2xl">
                                "Apply artificial intelligence only where mathematical equations need statistical discovery:"
                            </p>
                        </div>

                        <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                            <div class="mc-slot-box p-5 space-y-3 shadow-inner">
                                <div class="font-pixel text-[11px] text-[#00d2be] mc-text-shadow uppercase">
                                    "TACTICAL SUITABILITY ENGINE"
                                </div>
                                <h3 class="font-pixel text-xs sm:text-sm text-white mc-text-shadow">
                                    "EA FC Intelligence"
                                </h3>
                                <p class="text-xs text-zinc-300 font-mono leading-relaxed">
                                    "Scores role suitability with a frozen deterministic engine, solves 11-player squads, and explains every score through 77+ typed coach tools."
                                </p>
                                <a href="/work/ea-fc-intelligence" class="text-xs font-mono text-yellow-400 hover:underline flex items-center gap-1 font-bold pt-1">
                                    <span>"Read the Suitability Engine Architecture"</span>
                                    <IconChevronRight class="w-3.5 h-3.5" />
                                </a>
                            </div>

                            <div class="mc-slot-box p-5 space-y-3 shadow-inner">
                                <div class="font-pixel text-[11px] text-amber-400 mc-text-shadow uppercase">
                                    "VOICE PARSING & REVENUE FORECASTS"
                                </div>
                                <h3 class="font-pixel text-xs sm:text-sm text-white mc-text-shadow">
                                    "VyaparPulse (Smart India Hackathon)"
                                </h3>
                                <p class="text-xs text-zinc-300 font-mono leading-relaxed">
                                    "Processes offline verbal transactions via local Vosk STT, extracts structured entities with duplicate prevention, and forecasts 7-day revenues via XGBoost regressions."
                                </p>
                                <a href="/work/vyaparpulse" class="text-xs font-mono text-yellow-400 hover:underline flex items-center gap-1 font-bold pt-1">
                                    <span>"Read Speech & Forecasting Architecture"</span>
                                    <IconChevronRight class="w-3.5 h-3.5" />
                                </a>
                            </div>
                        </div>
                    </div>
                </VoxelPanel>

                // Experience & Education
                <section class="grid grid-cols-1 lg:grid-cols-12 gap-8">
                    <div class="lg:col-span-8 space-y-4">
                        <div class="border-b-4 border-[#121214] pb-2 flex flex-wrap items-center justify-between gap-2">
                            <div>
                                <div class="font-pixel text-[9px] uppercase text-emerald-400 mc-text-shadow">
                                    "EXPERIENCE TRAJECTORY"
                                </div>
                                <h2 class="font-pixel text-lg sm:text-xl text-white mc-text-shadow mt-1">
                                    "Active Professional Roles"
                                </h2>
                            </div>
                            <a href="/experience" class="font-pixel text-[9px] text-yellow-400 hover:text-white mc-text-shadow">
                                "TIMELINE ->"
                            </a>
                        </div>

                        <div class="space-y-4">
                            {EXPERIENCE
                                .iter()
                                .map(|exp| {
                                    view! {
                                        <VoxelCard material=VoxelMaterial::DarkIron class="p-5 space-y-2">
                                            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-1 border-b border-zinc-800 pb-2">
                                                <div class="font-pixel text-xs text-white mc-text-shadow">{exp.organization.clone()}</div>
                                                <VoxelBadge tone=VoxelBadgeTone::Amber size=VoxelBadgeSize::Sm>
                                                    {exp.period.clone()}
                                                </VoxelBadge>
                                            </div>
                                            <div class="text-xs font-mono text-[#00d2be] font-bold">{exp.role.clone()}</div>
                                            <div class="flex flex-wrap gap-1.5 pt-1">
                                                {exp.focus
                                                    .iter()
                                                    .map(|f| {
                                                        view! {
                                                            <span class="mc-slot-box text-[9px] px-2 py-0.5 font-mono text-zinc-300 border border-zinc-800">
                                                                {f.clone()}
                                                            </span>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </VoxelCard>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>

                    <div class="lg:col-span-4 space-y-5">
                        <div>
                            <div class="border-b-4 border-[#121214] pb-2 mb-3">
                                <div class="font-pixel text-[9px] uppercase text-[#ff8000] mc-text-shadow">
                                    "ACADEMIC CREDENTIALS"
                                </div>
                                <h2 class="font-pixel text-base text-white mc-text-shadow mt-1">
                                    "Education"
                                </h2>
                            </div>

                            <VoxelCard material=VoxelMaterial::Carbon class="p-4 space-y-2">
                                <div class="flex flex-wrap items-center justify-between gap-2">
                                    <div class="font-pixel text-xs text-white mc-text-shadow">{education.institution.clone()}</div>
                                    {education.period.clone().map(|p| {
                                        view! {
                                            <VoxelBadge tone=VoxelBadgeTone::Cyan size=VoxelBadgeSize::Sm>{p}</VoxelBadge>
                                        }
                                    })}
                                </div>
                                <div class="text-xs font-mono text-zinc-300">{education.program.clone()}</div>
                                {education.leadership.clone().map(|l| {
                                    view! {
                                        <div class="text-[10px] font-mono text-emerald-300">{l}</div>
                                    }
                                })}
                                <div class="text-[10px] font-mono text-zinc-400 pt-2 border-t border-zinc-800">
                                    "Focus: Numerical methods, distributed systems, algorithms & real-time computing."
                                </div>
                            </VoxelCard>
                        </div>

                        <div class="mc-slot-box p-4 space-y-2 border border-zinc-800">
                            <div class="font-pixel text-[9px] uppercase text-[#ff8000] mc-text-shadow">
                                "CURRENTLY BUILDING"
                            </div>
                            <ul class="text-xs font-mono text-zinc-300 space-y-1.5 pl-4 list-disc marker:text-[#ff8000]">
                                <li>"Multi-provider F1 live timing WebSocket ingestion"</li>
                                <li>"Quasi-transient vehicle weight transfer corner solver"</li>
                                <li>"Codemasters F1 UDP virtual race engineer"</li>
                            </ul>
                        </div>
                    </div>
                </section>

                // Technical Arsenal
                <section class="space-y-6">
                    <div class="border-b-4 border-[#121214] pb-3">
                        <div class="font-pixel text-[10px] uppercase text-emerald-400 mc-text-shadow">
                            "TECHNICAL ARSENAL"
                        </div>
                        <h2 class="font-pixel text-xl sm:text-2xl text-white mc-text-shadow mt-1">
                            "Tools & Systems Matrix"
                        </h2>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
                        {TECHNICAL_ARSENAL
                            .iter()
                            .map(|(cat, items)| {
                                view! {
                                    <VoxelCard material=VoxelMaterial::DarkIron class="p-4 space-y-2.5">
                                        <div class="font-pixel text-[10px] text-yellow-300 mc-text-shadow pb-1 border-b border-zinc-800 flex items-center justify-between">
                                            <span>{*cat}</span>
                                            <span class="font-mono text-[9px] text-zinc-500 font-normal">
                                                {format!("{} tools", items.len())}
                                            </span>
                                        </div>
                                        <div class="flex flex-wrap gap-1.5">
                                            {items
                                                .iter()
                                                .map(|item| {
                                                    view! {
                                                        <span class="mc-slot-box text-[9px] px-2 py-0.5 font-mono text-zinc-300 border border-zinc-800">
                                                            {*item}
                                                        </span>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    </VoxelCard>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>

                // Contact Uplink Banner
                <VoxelPanel
                    material=VoxelPanelMaterial::Carbon
                    title="COMMUNICATION UPLINK"
                    title_lamp=VoxelLampTone::Amber
                >
                    <div class="flex flex-col sm:flex-row items-center justify-between gap-6 p-2 sm:p-4 text-center sm:text-left">
                        <div class="space-y-2">
                            <div class="font-pixel text-[10px] uppercase text-[#ff8000] mc-text-shadow">
                                "TRANSMISSION CHANNEL"
                            </div>
                            <h2 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow leading-tight">
                                "LET'S BUILD SOMETHING USEFUL."
                            </h2>
                            <p class="text-xs sm:text-sm font-mono text-zinc-300 max-w-xl">
                                "Open to discussions about motorsport software engineering, telemetry architecture, and applied AI/ML systems."
                            </p>
                        </div>

                        <div class="flex flex-col sm:flex-row flex-wrap items-center gap-3">
                            <a href=email_href class="voxel-btn voxel-btn-gold px-5 py-3 text-xs flex items-center gap-2">
                                <IconMail class="w-4 h-4" />
                                <span>"EMAIL ASISH"</span>
                            </a>
                            <a href="/contact" class="voxel-btn px-4 py-3 text-xs text-yellow-300 hover:text-white">
                                "CONTACT DOSSIER"
                            </a>
                        </div>
                    </div>
                </VoxelPanel>
            </main>

            <PortfolioFooter />
        </>
    }
}
