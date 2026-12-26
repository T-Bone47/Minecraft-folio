use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    IconArrowUpRight, IconBox, IconChevronRight, IconShield, IconTerminal, VoxelBadge,
    VoxelBadgeSize, VoxelBadgeTone, VoxelCard, VoxelLampTone, VoxelMaterial, VoxelPanel,
    VoxelPanelMaterial,
};
use crate::pages::{
    domain_label, evidence_level_str, evidence_tone_class, metric_evidence_level, status_label,
};
use frontier_data::{PROJECTS, ProjectDomain, ProjectStatus, SITE_COUNTS};
use leptos::prelude::*;

const FILTERS: &[(&str, &str, Option<ProjectDomain>)] = &[
    ("all", "ALL SYSTEMS", None),
    ("motorsport", "MOTORSPORT", Some(ProjectDomain::Motorsport)),
    ("simulation", "SIMULATION", Some(ProjectDomain::Simulation)),
    ("ai-ml", "AI / ML", Some(ProjectDomain::AiMl)),
    ("game", "GAME", Some(ProjectDomain::Game)),
    ("data", "DATA", Some(ProjectDomain::Data)),
];

#[component]
pub fn WorkPage() -> impl IntoView {
    let active_filter = RwSignal::new(String::from("all"));
    let total = PROJECTS.len();
    let status_line = format!("SYSTEMS INDEXED: {} / {}", SITE_COUNTS.systems, total);

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-[#f4f4f5] font-sans selection:bg-[#ff8000] selection:text-black">
            <PortfolioNav />
            <RedstoneStatusBar
                status=status_line
                location="ALL CANONICAL ENGINEERING SYSTEMS DOCUMENTED"
                badge_text="WORLD"
                badge_label="ENTER 3D CAMPUS"
                badge_href="/world"
            />

            <main id="main-content" class="flex-1 max-w-6xl w-full mx-auto px-4 sm:px-6 py-10 sm:py-16 space-y-12">
                <header class="mc-sign p-6 sm:p-8 shadow-[0_6px_0_#000000]">
                    <div class="font-pixel text-[10px] text-yellow-300 mc-text-shadow-gold uppercase tracking-wider mb-2">
                        "CANONICAL SYSTEM ARCHIVE & LABORATORIES"
                    </div>
                    <h1 class="font-pixel text-2xl sm:text-4xl md:text-5xl text-white mc-text-shadow uppercase tracking-wide leading-tight">
                        "Engineering Systems"
                    </h1>
                    <div class="font-pixel text-xs sm:text-sm text-yellow-400 mc-text-shadow-gold mt-2 uppercase">
                        {format!("{} ENGINEERING SYSTEMS · TELEMETRY, SIMULATION & APPLIED AI", SITE_COUNTS.systems)}
                    </div>
                    <p class="text-xs sm:text-sm text-[#f5eedc] font-mono leading-relaxed mt-3 max-w-3xl">
                        "Canonical engineering systems spanning high-throughput telemetry pipelines, quasi-steady-state numerical lap simulation, AI virtual race engineering, and applied machine learning models. Every system prioritizes strict architectural boundary separation, mathematical verification, and decisive engineering utility. Metrics are labelled by evidence grade — nothing here is presented as verified unless it was measured on the real system."
                    </p>
                    <div class="flex flex-wrap items-center gap-3 mt-5 pt-4 border-t border-amber-800/60 font-mono text-xs">
                        <a href="/world" class="mc-btn-gold px-4 py-2.5 text-[10px] flex items-center gap-2">
                            <IconBox class="w-3.5 h-3.5" />
                            <span>"EXPLORE ALL IN 3D WORLD"</span>
                            <IconChevronRight class="w-3.5 h-3.5" />
                        </a>
                        <span class="font-pixel text-[9px] text-amber-200/80 mc-text-shadow-gold">
                            {format!("TOTAL SPECIFICATIONS: {} CANONICAL REPOSITORIES", total)}
                        </span>
                    </div>
                </header>

                // Filterable Engineering Index
                <section class="space-y-6" aria-label="Engineering index">
                    <div class="border-b-4 border-[#121214] pb-3">
                        <div class="font-pixel text-[10px] uppercase tracking-wider text-emerald-400 mc-text-shadow flex items-center gap-2">
                            <IconShield class="w-4 h-4" />
                            <span>"ENGINEERING INDEX"</span>
                        </div>
                        <h2 class="font-pixel text-xl sm:text-2xl text-white mc-text-shadow mt-1">
                            "All Systems, Filterable by Domain"
                        </h2>
                        <p class="text-xs font-mono text-zinc-400 mt-2 max-w-2xl">
                            "Every system is reachable here without entering the 3D world. Each entry carries its status, domain and evidence grade."
                        </p>
                    </div>

                    <div class="flex flex-wrap gap-2" role="group" aria-label="Filter systems by engineering domain">
                        {FILTERS
                            .iter()
                            .map(|(val, label, dom_opt)| {
                                let count = match dom_opt {
                                    None => total,
                                    Some(d) => PROJECTS.iter().filter(|p| p.domains.contains(d)).count(),
                                };
                                let val_click = (*val).to_string();
                                let val_cls = (*val).to_string();
                                let val_aria = (*val).to_string();
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| active_filter.set(val_click.clone())
                                        aria-pressed=move || if active_filter.get() == val_aria { "true" } else { "false" }
                                        class=move || {
                                            if active_filter.get() == val_cls {
                                                "px-3 py-1.5 font-pixel text-[9px] uppercase transition-all voxel-btn voxel-btn-gold text-yellow-300 shadow-[0_0_8px_rgba(255,170,0,0.4)]"
                                            } else {
                                                "px-3 py-1.5 font-pixel text-[9px] uppercase transition-all voxel-btn text-zinc-300 hover:text-white"
                                            }
                                        }
                                    >
                                        <span>{*label}</span>
                                        <span class="ml-1.5 text-zinc-400 font-mono">{format!("[{count}]")}</span>
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>

                    <p class="font-mono text-[11px] text-zinc-400" aria-live="polite">
                        {move || {
                            let filter = active_filter.get();
                            let count = FILTERS
                                .iter()
                                .find(|(v, _, _)| *v == filter)
                                .and_then(|(_, _, d)| *d)
                                .map(|d| PROJECTS.iter().filter(|p| p.domains.contains(&d)).count())
                                .unwrap_or(total);
                            format!("Showing {count} of {total} engineering systems")
                        }}
                    </p>

                    <div class="grid grid-cols-1 lg:grid-cols-2 gap-5">
                        {move || {
                            let filter = active_filter.get();
                            let dom = FILTERS
                                .iter()
                                .find(|(v, _, _)| *v == filter)
                                .and_then(|(_, _, d)| *d);
                            PROJECTS
                                .iter()
                                .filter(|p| match dom {
                                    None => true,
                                    Some(d) => p.domains.contains(&d),
                                })
                                .map(|project| {
                                    let tone = match project.status {
                                        ProjectStatus::Completed | ProjectStatus::Active => VoxelBadgeTone::Emerald,
                                        _ => VoxelBadgeTone::Amber,
                                    };
                                    let metrics = project.metrics.clone().unwrap_or_default();
                                    let detail_href = format!("/work/{}", project.slug);
                                    view! {
                                        <VoxelCard
                                            material=VoxelMaterial::DarkIron
                                            class="p-5 sm:p-6 flex flex-col gap-3 group hover:border-[#ff8000] transition-colors"
                                        >
                                            <div class="flex flex-wrap items-center gap-2 border-b border-zinc-800 pb-2">
                                                <VoxelBadge tone=tone size=VoxelBadgeSize::Sm>
                                                    {status_label(project.status)}
                                                </VoxelBadge>
                                                {project
                                                    .domains
                                                    .iter()
                                                    .map(|d| {
                                                        view! {
                                                            <VoxelBadge tone=VoxelBadgeTone::Neutral size=VoxelBadgeSize::Sm>
                                                                {domain_label(*d)}
                                                            </VoxelBadge>
                                                        }
                                                    })
                                                    .collect_view()}
                                                {project.is_game.unwrap_or(false).then(|| {
                                                    view! {
                                                        <VoxelBadge tone=VoxelBadgeTone::Amber size=VoxelBadgeSize::Sm>
                                                            "GAME"
                                                        </VoxelBadge>
                                                    }
                                                })}
                                            </div>

                                            <h3 class="font-pixel text-sm sm:text-base text-white group-hover:text-yellow-300 mc-text-shadow leading-snug transition-colors">
                                                {project.title.clone()}
                                            </h3>

                                            <p class="font-mono text-[11px] font-bold text-[#00d2be]">
                                                {project.tagline.clone()}
                                            </p>

                                            <p class="text-xs font-mono text-zinc-400 leading-relaxed">
                                                {project.description.clone()}
                                            </p>

                                            {(!metrics.is_empty()).then(|| {
                                                view! {
                                                    <div class="mc-slot-box p-3 grid grid-cols-2 gap-3 font-mono">
                                                        {metrics
                                                            .into_iter()
                                                            .take(4)
                                                            .map(|m| {
                                                                let grade = metric_evidence_level(&m);
                                                                let grade_cls = format!(
                                                                    "inline-block mt-1 font-pixel text-[7px] px-1 border {}",
                                                                    evidence_tone_class(grade)
                                                                );
                                                                view! {
                                                                    <div>
                                                                        <div class="font-pixel text-[11px] text-white mc-text-shadow">{m.value}</div>
                                                                        <div class="text-[9px] text-zinc-500 uppercase mt-0.5 leading-tight">{m.label}</div>
                                                                        <span class=grade_cls>{evidence_level_str(grade).to_uppercase()}</span>
                                                                    </div>
                                                                }
                                                            })
                                                            .collect_view()}
                                                    </div>
                                                }
                                            })}

                                            <div class="flex flex-wrap gap-1.5 pt-1">
                                                {project
                                                    .technologies
                                                    .iter()
                                                    .take(6)
                                                    .map(|tech| {
                                                        view! {
                                                            <span class="mc-slot-box px-2 py-0.5 text-[9px] font-mono text-zinc-300 border border-zinc-800">
                                                                {tech.clone()}
                                                            </span>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>

                                            <div class="flex items-center gap-4 mt-auto border-t border-zinc-800 pt-3">
                                                <a
                                                    href=detail_href
                                                    class="font-pixel text-[9px] text-yellow-300 hover:text-white flex items-center gap-1.5 mc-text-shadow transition-colors"
                                                >
                                                    <span>"OPEN CASE STUDY"</span>
                                                    <IconChevronRight class="w-3 h-3" />
                                                </a>
                                                <span class="font-mono text-[9px] text-zinc-500 ml-auto truncate">
                                                    {project.facility.clone()}
                                                </span>
                                            </div>
                                        </VoxelCard>
                                    }
                                })
                                .collect_view()
                        }}
                    </div>

                    <div class="mc-gui-box p-5 space-y-3">
                        <div class="font-pixel text-[9px] text-emerald-300 flex items-center gap-2">
                            <IconShield class="w-3.5 h-3.5" />
                            <span>"HOW TO READ THIS INDEX"</span>
                        </div>
                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-x-6 gap-y-1.5 font-mono text-[10px] text-zinc-400">
                            <p><span class="text-emerald-300">"VERIFIED / MEASURED"</span>" — engineering results measured on the real system."</p>
                            <p><span class="text-sky-300">"TESTED"</span>" — validated by an automated test suite or verification harness."</p>
                            <p><span class="text-amber-300">"ILLUSTRATIVE / SYNTHETIC"</span>" — demo visualisation, not a measured result."</p>
                            <p><span class="text-zinc-400">"IN DEVELOPMENT / PLANNED"</span>" — stated honestly rather than presented as finished."</p>
                        </div>
                        <p class="font-mono text-[10px] text-zinc-500 pt-1">
                            "Metrics identify their provenance. Repository-reported results have not been independently reproduced here. Where a number is not sourced, it is not shown."
                        </p>
                    </div>
                </section>

                // Detailed System Dossiers
                <section class="space-y-8">
                    <h2 class="font-pixel text-xl sm:text-2xl text-white mc-text-shadow border-b-4 border-[#121214] pb-3">
                        "Detailed System Specifications"
                    </h2>

                    {PROJECTS
                        .iter()
                        .enumerate()
                        .map(|(idx, proj)| {
                            let lamp = match proj.status {
                                ProjectStatus::Completed | ProjectStatus::Active => VoxelLampTone::Emerald,
                                _ => VoxelLampTone::Amber,
                            };
                            let tone = match proj.status {
                                ProjectStatus::Completed | ProjectStatus::Active => VoxelBadgeTone::Emerald,
                                _ => VoxelBadgeTone::Amber,
                            };
                            let title = format!("SYS-{:02} // {}", idx + 1, proj.facility.to_uppercase());
                            let detail_href = format!("/work/{}", proj.slug);
                            let decisions = proj.engineering_decisions.clone().unwrap_or_default();
                            let pipeline = proj.architecture.pipeline.clone().unwrap_or_default();
                            let repo = proj.links.repository.clone();
                            view! {
                                <VoxelPanel material=VoxelPanelMaterial::DarkIron title=title title_lamp=lamp>
                                    <div class="space-y-5 font-mono">
                                        <div class="flex flex-wrap items-center justify-between gap-2 border-b-2 border-zinc-800/80 pb-3">
                                            <div class="flex flex-wrap items-center gap-2 text-[10px] uppercase">
                                                <VoxelBadge tone=tone size=VoxelBadgeSize::Sm>
                                                    {status_label(proj.status)}
                                                </VoxelBadge>
                                                <span class="text-zinc-600">"|"</span>
                                                <span class="text-zinc-400 font-mono text-[10px]">
                                                    {format!("YEAR: {}", proj.year)}
                                                </span>
                                            </div>
                                            <div class="font-pixel text-[9px] text-zinc-400 mc-text-shadow">
                                                {match proj.status {
                                                    ProjectStatus::Completed | ProjectStatus::Active => "TIER: CANONICAL PRODUCTION",
                                                    ProjectStatus::NearCompletion | ProjectStatus::InDevelopment => "TIER: IN DEVELOPMENT",
                                                    ProjectStatus::Experimental => "TIER: EXPERIMENTAL PROTOTYPE",
                                                }}
                                            </div>
                                        </div>

                                        <div>
                                            <h3 class="font-pixel text-lg sm:text-xl text-white mc-text-shadow">
                                                {proj.title.clone()}
                                            </h3>
                                            {proj.is_game.unwrap_or(false).then(|| {
                                                view! {
                                                    <div class="mt-2 text-[10px] font-pixel text-amber-300 bg-amber-950/80 px-2.5 py-1 border-2 border-amber-600 mc-text-shadow inline-block">
                                                        "[GAME — IN DEVELOPMENT] F1 STRATEGY & TEAM MANAGEMENT"
                                                    </div>
                                                }
                                            })}
                                            <div class="font-pixel text-xs text-[#00d2be] mc-text-shadow mt-2">
                                                {proj.tagline.clone()}
                                            </div>
                                        </div>

                                        <div class="mc-slot-box p-3.5 text-xs sm:text-sm text-zinc-300 leading-relaxed border-l-4 border-l-[#ff8000]">
                                            {proj.description.clone()}
                                        </div>

                                        {(!decisions.is_empty()).then(|| {
                                            view! {
                                                <div class="mc-slot-box p-3.5 space-y-2">
                                                    <div class="font-pixel text-[9px] text-yellow-400 mc-text-shadow uppercase tracking-wider">
                                                        "ARCHITECTURAL GUARANTEES & KEY DECISIONS"
                                                    </div>
                                                    <ul class="text-xs text-zinc-300 space-y-1.5 pl-4 list-disc marker:text-[#ff8000]">
                                                        {decisions
                                                            .into_iter()
                                                            .take(3)
                                                            .map(|dec| {
                                                                view! {
                                                                    <li>
                                                                        <strong class="text-white">{format!("{}: ", dec.title)}</strong>
                                                                        {dec.rationale}
                                                                    </li>
                                                                }
                                                            })
                                                            .collect_view()}
                                                    </ul>
                                                </div>
                                            }
                                        })}

                                        {(!pipeline.is_empty()).then(|| {
                                            view! {
                                                <div class="mc-slot-box p-3 space-y-2">
                                                    <div class="font-pixel text-[9px] text-[#00d2be] mc-text-shadow uppercase tracking-wider">
                                                        "SYSTEM ARCHITECTURE PIPELINE"
                                                    </div>
                                                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-2 text-xs">
                                                        {pipeline
                                                            .into_iter()
                                                            .take(4)
                                                            .enumerate()
                                                            .map(|(sidx, stage)| {
                                                                let kids = stage.children.unwrap_or_default().join(", ");
                                                                view! {
                                                                    <div class="mc-item-chip p-2">
                                                                        <strong class="text-white block font-pixel text-[9px] mc-text-shadow">
                                                                            {format!("STAGE 0{}: {}", sidx + 1, stage.label)}
                                                                        </strong>
                                                                        {(!kids.is_empty()).then(|| {
                                                                            view! {
                                                                                <span class="text-zinc-400 text-[10px] block mt-0.5 truncate">{kids}</span>
                                                                            }
                                                                        })}
                                                                    </div>
                                                                }
                                                            })
                                                            .collect_view()}
                                                    </div>
                                                </div>
                                            }
                                        })}

                                        <div class="flex flex-wrap items-center gap-1.5 pt-1">
                                            {proj
                                                .technologies
                                                .iter()
                                                .map(|t| {
                                                    view! {
                                                        <span class="mc-item-chip px-2 py-1 text-[10px] text-zinc-300 font-mono">
                                                            {t.clone()}
                                                        </span>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>

                                        <div class="flex flex-wrap items-center gap-3 pt-3 border-t-2 border-zinc-800/80">
                                            <a
                                                href=detail_href
                                                class="voxel-btn voxel-btn-gold px-4 py-2 text-[10px] sm:text-xs flex items-center gap-2"
                                            >
                                                <IconTerminal class="w-3.5 h-3.5" />
                                                <span>"VIEW 10-CHAPTER CASE STUDY"</span>
                                                <IconChevronRight class="w-3.5 h-3.5" />
                                            </a>
                                            <a
                                                href="/world"
                                                class="voxel-btn px-3.5 py-2 text-[10px] sm:text-xs flex items-center gap-2 text-yellow-300 hover:text-white"
                                            >
                                                <IconBox class="w-3.5 h-3.5 text-yellow-300" />
                                                <span>"LOCATE IN 3D CAMPUS"</span>
                                            </a>
                                            {repo.map(|url| {
                                                view! {
                                                    <a
                                                        href=url
                                                        target="_blank"
                                                        rel="noopener noreferrer"
                                                        class="voxel-btn px-3 py-2 text-[10px] sm:text-xs flex items-center gap-1.5 sm:ml-auto text-zinc-300 hover:text-white"
                                                    >
                                                        <span>"SOURCE REPO"</span>
                                                        <IconArrowUpRight class="w-3.5 h-3.5" />
                                                    </a>
                                                }
                                            })}
                                        </div>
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
