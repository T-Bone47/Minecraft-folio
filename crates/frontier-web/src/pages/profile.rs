use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::voxel_ui::{IconFileText, IconMail, IconMapPin, IconNavGlyph, VoxelModal};
use frontier_data::{
    FACILITIES, PROFILE_DATA, ROLE_RESUMES, SITE_ASSETS, SITE_COUNTS, SystemStatusLevel, count_word,
};
use leptos::prelude::*;

/// Original crisp pixel-art SVG voxel race engineer avatar preview.
#[component]
pub fn VoxelEngineerAvatarSvg() -> impl IntoView {
    view! {
        <svg
            width="64"
            height="80"
            viewBox="0 0 16 20"
            shape-rendering="crispEdges"
            class="w-full h-full"
            role="img"
            aria-label="Chrome Era voxel race engineer avatar"
        >
            <rect x="4" y="1" width="8" height="2" fill="#171A20" />
            <rect x="3" y="2" width="10" height="2" fill="#D71D35" />
            <rect x="4" y="4" width="8" height="4" fill="#D4A373" />
            <rect x="5" y="5" width="2" height="1" fill="#171A20" />
            <rect x="9" y="5" width="2" height="1" fill="#171A20" />
            <rect x="6" y="7" width="4" height="1" fill="#9A6B4A" />
            <rect x="3" y="8" width="10" height="6" fill="#292D34" />
            <rect x="4" y="8" width="8" height="1" fill="#C8CDD2" />
            <rect x="6" y="9" width="4" height="4" fill="#D71D35" />
            <rect x="7" y="10" width="2" height="2" fill="#E8EBED" />
            <rect x="1" y="8" width="2" height="6" fill="#292D34" />
            <rect x="1" y="13" width="2" height="1" fill="#D4A373" />
            <rect x="13" y="8" width="2" height="6" fill="#292D34" />
            <rect x="13" y="13" width="2" height="1" fill="#D4A373" />
            <rect x="12" y="10" width="3" height="2" fill="#22D3EE" />
            <rect x="4" y="14" width="3" height="5" fill="#191B20" />
            <rect x="9" y="14" width="3" height="5" fill="#191B20" />
            <rect x="4" y="19" width="3" height="1" fill="#C8CDD2" />
            <rect x="9" y="19" width="3" height="1" fill="#C8CDD2" />
        </svg>
    }
}

fn status_level_str(level: SystemStatusLevel) -> &'static str {
    match level {
        SystemStatusLevel::Online => "ONLINE",
        SystemStatusLevel::Ready => "READY",
        SystemStatusLevel::Standby => "STANDBY",
    }
}

#[component]
pub fn ProfilePage() -> impl IntoView {
    let profile = &*PROFILE_DATA;
    let modal_open = RwSignal::new(false);
    let dirt_mode = RwSignal::new(false);
    let facilities_word = count_word(SITE_COUNTS.facilities, false).to_uppercase();
    let resume_href = SITE_ASSETS.resume_pdf.to_string();
    let email_href = format!("mailto:{}", profile.links.email);

    #[cfg(target_arch = "wasm32")]
    {
        use crate::components::focus;
        use crate::state::AppState;
        use leptos_router::hooks::use_navigate;
        let navigate = use_navigate();
        let app_state = use_context::<AppState>();
        let _dossier_key =
            window_event_listener(leptos::ev::keydown, move |e: web_sys::KeyboardEvent| {
                if e.repeat()
                    || e.ctrl_key()
                    || e.meta_key()
                    || e.alt_key()
                    || focus::is_text_input_target(e.target())
                    || modal_open.try_get_untracked().unwrap_or(false)
                    || app_state
                        .as_ref()
                        .is_some_and(|s| s.cli_open.try_get_untracked().unwrap_or(false))
                {
                    return;
                }
                if matches!(e.key().as_str(), "p" | "P") {
                    e.prevent_default();
                    navigate("/dossier?track=architect", Default::default());
                }
            });
    }

    view! {
        <div class=move || {
            if dirt_mode.get() {
                "min-h-screen flex flex-col mc-dirt-bg text-[#f4f4f5] font-sans transition-colors duration-300"
            } else {
                "min-h-screen flex flex-col technical-grid-bg text-[#f4f4f5] font-sans transition-colors duration-300"
            }
        }>
            <PortfolioNav />

            <main id="main-content" class="flex-1 flex flex-col items-center justify-center px-3 sm:px-6 py-8 sm:py-12 max-w-4xl mx-auto w-full space-y-6">
                <div class="w-full mc-panel-dark px-3 sm:px-4 py-2 border-2 border-[#52525b] flex flex-wrap items-center justify-between gap-2 text-[10px] font-mono">
                    <div class="flex items-center gap-2">
                        <span class="px-2 py-0.5 mc-btn-gold text-white font-pixel text-[9px]">"ASISH ENG #47"</span>
                        <span class="text-zinc-300 hidden sm:inline">{profile.name.clone()}</span>
                    </div>
                    <div class="flex items-center gap-2">
                        <button
                            type="button"
                            on:click=move |_| dirt_mode.update(|v| *v = !*v)
                            class="mc-btn px-2 py-1 text-[9px] font-pixel text-amber-300 hover:text-white"
                        >
                            {move || if dirt_mode.get() { "THEME: MC DIRT" } else { "THEME: 3D WORLD" }}
                        </button>
                        <a href="/world" class="mc-btn-gold px-3 py-1 text-[9px] font-pixel">
                            "PLAY"
                        </a>
                    </div>
                </div>

                <div class="text-center space-y-2">
                    <div class="inline-block font-pixel text-[9px] text-amber-300 bg-black/50 px-3 py-1 border border-amber-600/60">
                        "CHROME ERA ENGINEERING CAMPUS"
                    </div>
                    <h1 class="text-2xl sm:text-3xl md:text-5xl font-pixel text-[#ffaa00] mc-text-shadow-gold tracking-wider uppercase">
                        "ASISH: THE ENGINEERING FRONTIER"
                    </h1>
                    <p class="text-xs sm:text-sm font-mono text-zinc-200 max-w-2xl mx-auto leading-relaxed">
                        "Motorsport Software & AI/ML Systems Engineer. Interactive 3D voxel campus showcasing F1 telemetry streaming, lap-time simulation solvers, and neural architectures."
                    </p>
                </div>

                <div class="mc-panel-dark p-4 sm:p-5 border-4 border-[#71717a] shadow-2xl w-full max-w-2xl space-y-3">
                    <div class="flex flex-wrap items-center justify-between gap-2 px-1">
                        <span class="text-[10px] font-pixel text-emerald-400">"CAMPUS BADGE: 47"</span>
                        <span class="text-[9px] font-mono text-zinc-300 font-bold">
                            {format!("CAMPUS: {facilities_word} ENGINEERING FACILITIES")}
                        </span>
                    </div>
                    <div class="w-full h-2.5 mc-xp-bar-bg overflow-hidden">
                        <div class="h-full w-full mc-xp-bar-fill"></div>
                    </div>
                    <a
                        href="/world"
                        class="w-full py-3.5 px-6 mc-btn-gold text-xs sm:text-base font-pixel text-white flex items-center justify-center gap-3 uppercase tracking-wider shadow-[0_0_24px_rgba(255,128,0,0.5)]"
                    >
                        <span>"PLAY: ENTER 3D WORLD"</span>
                    </a>
                    <div class="grid grid-cols-2 sm:grid-cols-4 gap-2 font-pixel text-[10px]">
                        <button
                            type="button"
                            data-testid="open-profile-dossier"
                            on:click=move |_| modal_open.set(true)
                            class="mc-btn-stone py-2 px-2 text-zinc-100 hover:text-white"
                        >
                            "DOSSIER [P]"
                        </button>
                        <a href=resume_href.clone() download="Asish_Oliver_M_Resume.pdf" class="mc-btn-stone py-2 px-2 flex items-center justify-center gap-1 text-sky-200 hover:text-white">
                            <IconFileText class="w-3 h-3 text-sky-400" />
                            <span>"RESUME"</span>
                        </a>
                        <a href="/work" class="mc-btn-stone py-2 px-2 flex items-center justify-center text-emerald-200 hover:text-white">
                            "2D LIST"
                        </a>
                        <a href=profile.links.github.clone() target="_blank" rel="noopener noreferrer" class="mc-btn-stone py-2 px-2 flex items-center justify-center gap-1 text-zinc-200 hover:text-white">
                            <IconNavGlyph kind="github" class="w-3 h-3" />
                            <span>"GITHUB"</span>
                        </a>
                    </div>
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-3 gap-3 w-full max-w-3xl text-left font-mono">
                    <div class="mc-gui-box p-3 flex items-center gap-3">
                        <div class="w-14 h-16 mc-slot-box p-1 shrink-0 bg-black/60">
                            <VoxelEngineerAvatarSvg />
                        </div>
                        <div class="min-w-0 text-[11px] space-y-0.5">
                            <div class="font-pixel text-[9px] text-[#ffaa00] truncate">{profile.name.clone()}</div>
                            <div class="text-[10px] text-zinc-300 font-bold truncate">"VIT-AP University"</div>
                            <div class="text-[9px] text-zinc-400 truncate flex items-center gap-1">
                                <IconMapPin class="w-3 h-3 text-red-400 shrink-0" />
                                <span>"Trichy, Tamil Nadu"</span>
                            </div>
                            <a href="/avatar" class="underline text-zinc-100 text-[10px]">"Inspect 3D avatar ->"</a>
                        </div>
                    </div>

                    <div class="mc-gui-box p-3 text-[10px] space-y-1">
                        <div class="flex items-center justify-between text-zinc-400 border-b border-zinc-700/80 pb-1">
                            <span class="font-bold text-[#00d2be]">"MOTORSPORT SPEC"</span>
                            <span class="text-[#ff8000] font-bold">"#47"</span>
                        </div>
                        <div class="text-zinc-300 text-[9px] space-y-0.5">
                            <div><span class="text-zinc-500">"SPEED: "</span><strong class="text-sky-300">"SIMULATION DEMO"</strong></div>
                            <div><span class="text-zinc-500">"MODEL: "</span><span class="text-white">"FIXED-STEP 60 HZ"</span></div>
                            <div class="truncate"><span class="text-zinc-500">"ROLE: "</span><span class="text-amber-300">"AI/ML & SWE"</span></div>
                        </div>
                    </div>

                    <div class="mc-gui-box p-3 text-[10px] space-y-1">
                        <div class="flex items-center justify-between text-zinc-400 border-b border-zinc-700/80 pb-1">
                            <span class="font-bold text-amber-300">"CAMPUS MAP"</span>
                            <span class="text-emerald-400 font-bold">{format!("{} HUBS", SITE_COUNTS.facilities)}</span>
                        </div>
                        <div class="grid grid-cols-2 gap-1 text-[8px] font-mono">
                            {FACILITIES
                                .iter()
                                .map(|fac| {
                                    view! {
                                        <span class="p-1 mc-slot-box truncate text-zinc-200">{fac.code.clone()}</span>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                </div>

                <p class="text-[10px] font-mono text-zinc-400 text-center">
                    "INDEPENDENT PORTFOLIO · NO OFFICIAL F1 AFFILIATION"
                </p>
            </main>

            <VoxelModal is_open=modal_open title="ASISH OLIVER M — PROFILE DOSSIER" max_width="max-w-3xl">
                <div class="space-y-5 font-mono">
                    <div class="flex flex-col sm:flex-row items-center sm:items-start gap-5 border-b-2 border-zinc-700 pb-4">
                        <div class="relative shrink-0 w-24 h-28 bg-[#1e1b18] border-2 border-[#ff8000]/70 flex items-center justify-center overflow-hidden p-1">
                            <img
                                src=profile.avatar.src.clone()
                                alt=profile.avatar.alt.clone()
                                class="w-full h-full object-contain"
                            />
                        </div>
                        <div class="text-center sm:text-left flex-1 space-y-1.5">
                            <div class="font-pixel text-[9px] text-amber-400 tracking-widest uppercase">
                                {format!("{} // {}", profile.metadata.discipline, profile.metadata.year)}
                            </div>
                            <h2 class="font-pixel text-lg sm:text-xl text-white">{profile.name.clone()}</h2>
                            <div class="text-xs font-bold text-sky-300">{profile.roles.join(" · ")}</div>
                            <p class="text-xs text-zinc-300 leading-relaxed">{profile.statement.clone()}</p>
                            <div class="text-[10px] text-zinc-400 pt-1">
                                {format!("{} • {}", profile.location.display, profile.education.institution)}
                            </div>
                        </div>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                        <div class="space-y-3">
                            <h3 class="font-pixel text-xs text-amber-400">"EXPERIENCE & EDUCATION"</h3>
                            {profile
                                .experience
                                .iter()
                                .map(|exp| {
                                    view! {
                                        <div class="p-3 bg-zinc-900/90 border border-zinc-800 space-y-1">
                                            <div class="flex flex-wrap justify-between gap-1">
                                                <span class="font-bold text-xs text-zinc-100">{exp.title.clone()}</span>
                                                <span class="text-[9px] text-amber-400">{exp.period.clone()}</span>
                                            </div>
                                            <div class="text-[11px] text-sky-400">{exp.company.clone()}</div>
                                            <p class="text-[11px] text-zinc-400 leading-relaxed">{exp.description.clone()}</p>
                                        </div>
                                    }
                                })
                                .collect_view()}
                            <div class="p-3 bg-zinc-900/90 border border-zinc-800 text-xs space-y-0.5">
                                <div class="font-bold text-zinc-100">{profile.education.institution.clone()}</div>
                                <div class="text-amber-400 text-[11px]">
                                    {format!("{} — {}", profile.education.degree, profile.education.specialization)}
                                </div>
                            </div>
                        </div>

                        <div class="space-y-3">
                            <h3 class="font-pixel text-xs text-emerald-400">"SYSTEM AVAILABILITY"</h3>
                            <div class="p-3 bg-black/60 border border-zinc-800 space-y-1.5 text-[11px]">
                                {profile
                                    .system_status
                                    .iter()
                                    .map(|s| {
                                        let bars = "█".repeat(usize::from(s.bars));
                                        view! {
                                            <div class="flex items-center justify-between gap-2">
                                                <span class="text-zinc-400">{s.system.clone()}</span>
                                                <div class="flex items-center gap-2 shrink-0">
                                                    <span class="text-emerald-500 font-bold">{bars}</span>
                                                    <span class="text-emerald-400 font-bold text-[10px]">{status_level_str(s.status)}</span>
                                                </div>
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </div>

                            <div class="grid grid-cols-2 gap-2">
                                <a href=profile.links.github.clone() target="_blank" rel="noopener noreferrer" class="mc-btn p-2 text-center text-[10px] text-zinc-200 hover:text-white flex items-center justify-center gap-1">
                                    <IconNavGlyph kind="github" class="w-3.5 h-3.5" />
                                    <span>"GITHUB"</span>
                                </a>
                                <a href=profile.links.linkedin.clone() target="_blank" rel="noopener noreferrer" class="mc-btn p-2 text-center text-[10px] text-zinc-200 hover:text-white flex items-center justify-center gap-1">
                                    <IconNavGlyph kind="linkedin" class="w-3.5 h-3.5 text-sky-400" />
                                    <span>"LINKEDIN"</span>
                                </a>
                                <a href=email_href.clone() class="mc-btn p-2 text-center text-[10px] text-zinc-200 hover:text-white flex items-center justify-center gap-1">
                                    <IconMail class="w-3.5 h-3.5 text-emerald-400" />
                                    <span>"EMAIL"</span>
                                </a>
                                <a href=resume_href.clone() download="Asish_Oliver_M_Resume.pdf" class="mc-btn p-2 text-center text-[10px] text-sky-300 hover:text-white flex items-center justify-center gap-1">
                                    <IconFileText class="w-3.5 h-3.5 text-sky-400" />
                                    <span>"RESUME"</span>
                                </a>
                            </div>

                            <div class="grid grid-cols-2 gap-2">
                                {ROLE_RESUMES
                                    .iter()
                                    .map(|r| {
                                        view! {
                                            <a href=r.pdf_href.clone() download=r.file_name.clone() class="mc-btn p-1.5 text-center text-[9px] text-sky-200 hover:text-white">
                                                {r.short_label.clone()}
                                            </a>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                    </div>

                    <div class="flex flex-wrap items-center justify-between gap-2 pt-3 border-t border-zinc-700">
                        <a href="/avatar" class="underline text-xs text-cyan-300 hover:text-white">"Inspect 3D Race Engineer ->"</a>
                        <div class="flex items-center gap-2">
                            <a href="/world" class="mc-btn-gold px-4 py-2 text-[10px] font-pixel">"ENTER WORLD"</a>
                            <button type="button" on:click=move |_| modal_open.set(false) class="mc-btn px-4 py-2 text-[10px] font-pixel">
                                "CLOSE"
                            </button>
                        </div>
                    </div>
                </div>
            </VoxelModal>

            <PortfolioFooter />
        </div>
    }
}
