use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{IconBox, IconChevronRight, IconMapPin};
use frontier_data::{EDUCATION, EXPERIENCE, SITE_COUNTS, SITE_IDENTITY_DATA};
use leptos::prelude::*;

#[component]
pub fn AboutPage() -> impl IntoView {
    let identity = &*SITE_IDENTITY_DATA;
    let education = &*EDUCATION;

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-[#f4f4f5] font-sans selection:bg-[#ff8000] selection:text-black">
            <PortfolioNav />
            <RedstoneStatusBar
                status="LORE CODEX: INSCRIBED"
                location="TRICHY, TAMIL NADU, INDIA [10.7905° N, 78.7047° E]"
                badge_text="CAMPUS"
                badge_label="VISIT 3D WORLD"
                badge_href="/world"
            />

            <main id="main-content" class="flex-1 max-w-4xl w-full mx-auto px-4 sm:px-6 py-10 sm:py-16 space-y-12">
                <header class="mc-sign p-6 sm:p-8 shadow-[0_6px_0_#000000]">
                    <div class="font-pixel text-[10px] text-yellow-300 mc-text-shadow-gold uppercase tracking-wider mb-2">
                        "ENGINEERING BACKGROUND & INSCRIBED LORE"
                    </div>
                    <h1 class="font-pixel text-2xl sm:text-4xl md:text-5xl text-white mc-text-shadow uppercase tracking-wide leading-tight">
                        {format!("About {}", identity.name)}
                    </h1>
                    <div class="font-pixel text-xs sm:text-sm text-yellow-400 mc-text-shadow-gold mt-2 uppercase">
                        "AI / ML ENGINEER · SOFTWARE ENGINEER · FULL STACK DEVELOPER"
                    </div>
                    <p class="text-xs sm:text-sm text-[#f5eedc] font-mono leading-relaxed mt-3 max-w-3xl">
                        "Based in Trichy, Tamil Nadu, India. Developing applied machine learning, backend and full-stack software, and real-time telemetry systems for engineering problems. Motorsport software is the domain edge."
                    </p>
                    <div class="flex items-center gap-2 text-[10px] text-amber-200/90 font-pixel mt-4 pt-3 border-t border-amber-800/60 mc-text-shadow-gold">
                        <IconMapPin class="w-3.5 h-3.5 text-amber-400 shrink-0" />
                        <span>"COORDINATES: 10.7905° N, 78.7047° E · AVAILABLE GLOBALLY"</span>
                    </div>
                </header>

                <div class="space-y-8 font-mono">
                    <article class="mc-gui-box p-6 sm:p-8 space-y-4 hover:border-[#ff8000] transition-colors">
                        <div class="flex items-center gap-2 border-b-2 border-[#121214] pb-3">
                            <span class="w-2.5 h-2.5 bg-[#ff8000]" aria-hidden="true"></span>
                            <h2 class="font-pixel text-xs sm:text-sm text-white mc-text-shadow uppercase">
                                "CHAPTER I // WHO AM I & WHAT DRIVES MY WORK?"
                            </h2>
                        </div>
                        <div class="mc-slot-box p-4 text-xs sm:text-sm text-zinc-300 leading-relaxed space-y-3 border-l-4 border-l-[#ff8000]">
                            <p>
                                "I am an engineer driven by high-consequence technical systems. While many developers build consumer CRUD interfaces or marketing pages, I am drawn to domains where physical constraints dictate software architecture, milliseconds matter, and real-time data informs critical competitive decisions."
                            </p>
                            <p>
                                "Engineering problems are fascinating because they require extracting decisive, deterministic actions from noisy, incomplete, high-velocity data. Code, simulation physics, telemetry streams, and machine learning models are the modern instruments for solving them."
                            </p>
                        </div>
                    </article>

                    <article class="mc-gui-box p-6 sm:p-8 space-y-4 hover:border-sky-500 transition-colors">
                        <div class="flex items-center gap-2 border-b-2 border-[#121214] pb-3">
                            <span class="w-2.5 h-2.5 bg-sky-400" aria-hidden="true"></span>
                            <h2 class="font-pixel text-xs sm:text-sm text-white mc-text-shadow uppercase">
                                "CHAPTER II // WHY MOTORSPORT?"
                            </h2>
                        </div>
                        <div class="mc-slot-box p-4 text-xs sm:text-sm text-zinc-300 leading-relaxed space-y-3 border-l-4 border-l-sky-500">
                            <p>
                                "Motorsport is the ultimate proving ground for software systems and engineering discipline. On an F1 pit wall, there is zero tolerance for architectural hand-waving:"
                            </p>
                            <ul class="space-y-2 pl-4 list-disc marker:text-sky-400 text-xs">
                                <li><strong class="text-white">"High Frequency & Harsh Streams: "</strong>"Hundreds of telemetry channels stream at 10 to 200 Hz across suspension strain, tyre thermography, hydraulic pressure, and GPS position."</li>
                                <li><strong class="text-white">"Mathematical Ground Truth: "</strong>"Aerodynamic drag, friction circles, and vehicle inertia are governed by physics. If your numerical lap simulator diverges, no marketing can hide it."</li>
                                <li><strong class="text-white">"Decisive Decision Loops: "</strong>"An undercut pit window delta calculation is useless if it takes 30 seconds to compute. It must execute deterministically in sub-second time before the car reaches the next apex."</li>
                            </ul>
                        </div>
                    </article>

                    <article class="mc-gui-box p-6 sm:p-8 space-y-4 hover:border-emerald-500 transition-colors">
                        <div class="flex items-center gap-2 border-b-2 border-[#121214] pb-3">
                            <span class="w-2.5 h-2.5 bg-emerald-400" aria-hidden="true"></span>
                            <h2 class="font-pixel text-xs sm:text-sm text-white mc-text-shadow uppercase">
                                "CHAPTER III // WHY SOFTWARE & SIMULATION?"
                            </h2>
                        </div>
                        <div class="mc-slot-box p-4 text-xs sm:text-sm text-zinc-300 leading-relaxed space-y-3 border-l-4 border-l-emerald-500">
                            <p>
                                "Software is how engineering equations become operational reality. In my work, software is not an afterthought layer—it is the deterministic foundation that ingests UDP packets, runs quasi-steady numerical solvers, and coordinates distributed strategy simulations."
                            </p>
                            <p>
                                "I build systems with clear boundary decoupling: network packet ingestors do not touch UI rendering; numerical ODE solvers run independently of database writes; and telemetry feeds maintain mathematical guarantees regardless of consumer load."
                            </p>
                        </div>
                    </article>

                    <article class="mc-gui-box p-6 sm:p-8 space-y-4 hover:border-purple-500 transition-colors">
                        <div class="flex items-center gap-2 border-b-2 border-[#121214] pb-3">
                            <span class="w-2.5 h-2.5 bg-purple-400" aria-hidden="true"></span>
                            <h2 class="font-pixel text-xs sm:text-sm text-white mc-text-shadow uppercase">
                                "CHAPTER IV // WHY AI & MACHINE LEARNING?"
                            </h2>
                        </div>
                        <div class="mc-slot-box p-4 text-xs sm:text-sm text-zinc-300 leading-relaxed space-y-3 border-l-4 border-l-purple-500">
                            <p>
                                "Machine learning should only be deployed where closed-form physics equations fail. For predicting non-linear tyre thermal degradation, transcribing cockpit radio through offline speech models (Vosk), or synthesizing multi-dimensional tactical options, AI provides powerful approximations."
                            </p>
                            <p>
                                "My philosophy is grounded: physics-first where physics exists, machine learning where empirical complexity demands representation learning."
                            </p>
                        </div>
                    </article>

                    <article class="mc-gui-box p-6 sm:p-8 space-y-4 hover:border-yellow-500 transition-colors">
                        <div class="flex items-center gap-2 border-b-2 border-[#121214] pb-3">
                            <span class="w-2.5 h-2.5 bg-yellow-400" aria-hidden="true"></span>
                            <h2 class="font-pixel text-xs sm:text-sm text-white mc-text-shadow uppercase">
                                "CHAPTER V // WHY THE MINECRAFT VOXEL WORLD?"
                            </h2>
                        </div>
                        <div class="mc-slot-box p-4 text-xs sm:text-sm text-zinc-300 leading-relaxed space-y-3 border-l-4 border-l-yellow-500">
                            <p>
                                "Most developer portfolios are identical: clean white or dark SaaS templates that visitors skim and forget in 15 seconds."
                            </p>
                            <p>
                                "Minecraft is the universal language of spatial exploration, block construction, and creativity. By building an interactive voxel motorsport engineering facility with circuits, telemetry towers, and lab buildings, visitors can physically inspect my projects as tangible research facilities."
                            </p>
                            <p class="italic text-yellow-300">
                                "\"Minecraft is the visual language. Motorsport is the world. Software is the infrastructure. Simulation is the laboratory. AI/ML is the intelligence layer. Engineering decisions are the purpose.\""
                            </p>
                        </div>
                    </article>

                    // Grounded Academic & Experience Summary
                    <article class="mc-gui-box p-6 sm:p-8 space-y-4">
                        <h2 class="font-pixel text-xs sm:text-sm text-white mc-text-shadow uppercase border-b-2 border-[#121214] pb-3">
                            "CHAPTER VI // EDUCATION, EXPERIENCE & AFFILIATION"
                        </h2>
                        <div class="grid grid-cols-1 md:grid-cols-2 gap-4 text-xs">
                            <div class="mc-slot-box p-4 space-y-1.5">
                                <div class="font-pixel text-[10px] text-sky-400 uppercase">{education.institution.clone()}</div>
                                <div class="text-white font-semibold">{education.program.clone()}</div>
                                {education.period.clone().map(|p| view! { <div class="text-zinc-400">{p}</div> })}
                                {education.leadership.clone().map(|l| view! { <div class="text-emerald-300 text-[11px]">{l}</div> })}
                            </div>
                            <div class="mc-slot-box p-4 space-y-2">
                                {EXPERIENCE
                                    .iter()
                                    .map(|exp| {
                                        view! {
                                            <div class="space-y-1">
                                                <div class="font-pixel text-[10px] text-amber-300 uppercase">
                                                    {format!("{} · {}", exp.organization, exp.period)}
                                                </div>
                                                <div class="text-white font-semibold">{exp.role.clone()}</div>
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                                <p class="text-[11px] text-zinc-400 pt-1 border-t border-zinc-800">
                                    "Independent portfolio with no official Formula 1, FIA, or McLaren affiliation. All grades and metrics are author-reported or repository-documented."
                                </p>
                            </div>
                        </div>
                    </article>
                </div>

                <div class="mc-gui-box p-6 flex flex-col sm:flex-row items-center justify-between gap-4 font-mono">
                    <div>
                        <div class="font-pixel text-sm text-white mc-text-shadow">
                            "Ready to explore the campus?"
                        </div>
                        <div class="text-xs text-zinc-400 mt-1">
                            {format!("Walk the 3D circuit, inspect the voxel chassis, and trigger all {} facilities.", SITE_COUNTS.facilities)}
                        </div>
                    </div>
                    <a href="/world" class="mc-btn-gold px-4 py-2.5 text-xs flex items-center gap-2 shrink-0">
                        <IconBox class="w-4 h-4" />
                        <span>"ENTER 3D WORLD"</span>
                        <IconChevronRight class="w-3.5 h-3.5" />
                    </a>
                </div>
            </main>

            <PortfolioFooter />
        </div>
    }
}
