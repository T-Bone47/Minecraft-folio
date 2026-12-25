use crate::components::world::bridge::{InboundCommand, WorldUiState, dispatch_command};
use frontier_data::{PROFILE_DATA, SITE_ASSETS, SITE_COUNTS, count_word};
use leptos::prelude::*;

#[component]
pub fn WorldBootOverlay(ui: WorldUiState) -> impl IntoView {
    let dirt_mode = RwSignal::new(false);
    let profile = &*PROFILE_DATA;
    let facilities_word = count_word(SITE_COUNTS.facilities, false).to_uppercase();
    let resume_href = SITE_ASSETS.resume_pdf;
    let avatar_alt = profile.avatar.alt.clone();
    let profile_name = profile.name.clone();

    let toggle_audio = move |_| {
        let next = !ui.audio_muted.get_untracked();
        ui.audio_muted.set(next);
        dispatch_command(InboundCommand::SetAudioMuted(next));
    };

    view! {
        <Show when=move || ui.show_boot.get()>
            <div
                class=move || {
                    if dirt_mode.get() {
                        "fixed inset-0 z-50 flex flex-col justify-between px-3 pb-3 pt-9 sm:px-5 sm:pb-5 sm:pt-9 select-none overflow-y-auto overflow-x-hidden font-sans mc-dirt-bg text-[#f4f4f5]"
                    } else {
                        "fixed inset-0 z-50 flex flex-col justify-between px-3 pb-3 pt-9 sm:px-5 sm:pb-5 sm:pt-9 select-none overflow-y-auto overflow-x-hidden font-sans bg-black/55 backdrop-blur-[1.5px] text-[#f4f4f5]"
                    }
                }
            >
                <header class="relative z-10 flex flex-col gap-1.5 mc-panel-dark px-3 sm:px-4 py-2 border-2 border-[#52525b] shadow-2xl">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <div class="flex items-center gap-2 sm:gap-3">
                            <a
                                href="/"
                                class="mc-btn px-2.5 py-1 text-[10px] font-pixel text-white"
                            >
                                "<- HOME"
                            </a>
                            <span class="px-2.5 py-1 mc-btn-gold text-white font-black text-[10px] font-pixel tracking-wider">
                                "ASISH ENG #47"
                            </span>
                            <span class="hidden md:inline text-xs font-mono font-bold text-zinc-200">
                                {profile_name.clone()}
                            </span>
                        </div>
                        <div class="flex items-center gap-2">
                            <button
                                type="button"
                                on:click=move |_| dirt_mode.update(|v| *v = !*v)
                                class="mc-btn px-2 py-1 text-[9px] font-pixel text-amber-300 hover:text-white"
                            >
                                {move || if dirt_mode.get() { "THEME: MC DIRT" } else { "THEME: 3D WORLD" }}
                            </button>
                            <button
                                type="button"
                                aria-label=move || if ui.audio_muted.get() { "Unmute pit audio" } else { "Mute pit audio" }
                                on:click=toggle_audio
                                class="mc-btn px-2 py-1 text-[9px] font-pixel text-zinc-200"
                            >
                                {move || if ui.audio_muted.get() { "AUDIO OFF" } else { "AUDIO ON" }}
                            </button>
                            <button
                                type="button"
                                on:click=move |_| ui.enter_world()
                                class="mc-btn mc-btn-primary px-3 py-1 text-[10px] font-pixel text-white"
                            >
                                "PLAY"
                            </button>
                        </div>
                    </div>
                    <div class="flex flex-wrap items-center justify-between text-[10px] font-mono text-zinc-300 border-t border-zinc-700/80 pt-1">
                        <span>"FICTIONAL CIRCUIT | ASISH MOTORSPORT PARK | SIMULATION DEMO"</span>
                        <span class="hidden lg:inline text-amber-300">
                            "[ ENTER / SPACE : PLAY ] · [ P : DOSSIER ] · [ B : THEME ]"
                        </span>
                    </div>
                </header>

                <div class="relative z-10 flex flex-col items-center justify-center my-auto py-4 px-2 text-center max-w-4xl mx-auto w-full">
                    <div
                        class="inline-block font-pixel text-[9px] sm:text-[11px] mc-splash-text bg-black/50 border border-[#D71D35]/70 px-3 py-1 mb-5"
                        style="position:static;transform:none;animation:none;"
                    >
                        "CHROME ERA ENGINEERING CAMPUS"
                    </div>
                    <h1 class="text-2xl sm:text-3xl md:text-5xl font-black font-pixel text-[#ffaa00] mc-text-shadow-gold tracking-wider uppercase mb-3">
                        "ASISH: THE ENGINEERING FRONTIER"
                    </h1>
                    <p class="text-xs sm:text-sm font-mono text-zinc-200 max-w-2xl mb-4 leading-relaxed">
                        "Motorsport Software & AI/ML Systems Engineer. Interactive 3D voxel campus showcasing F1 telemetry streaming, lap-time simulation solvers, and neural architectures."
                    </p>

                    <div class="mc-panel-dark p-3 sm:p-4 border-4 border-[#71717a] shadow-2xl w-full max-w-2xl mb-4">
                        <div class="flex items-center justify-between mb-2 px-1">
                            <span class="text-[10px] font-pixel text-emerald-400">"CAMPUS BADGE: 47"</span>
                            <span class="text-[9px] font-mono text-zinc-400 font-bold">
                                {format!("CAMPUS: {} ENGINEERING FACILITIES", facilities_word.clone())}
                            </span>
                        </div>
                        <div class="w-full h-2.5 mc-xp-bar-bg mb-3 overflow-hidden">
                            <div class="h-full w-full mc-xp-bar-fill"></div>
                        </div>

                        <button
                            type="button"
                            on:click=move |_| ui.enter_world()
                            class="w-full py-3.5 px-6 mc-btn-gold text-sm sm:text-base font-pixel text-white flex items-center justify-center gap-3 cursor-pointer uppercase tracking-wider"
                        >
                            <span>"PLAY: ENTER 3D WORLD"</span>
                            <span class="text-[10px] text-yellow-200 font-mono bg-black/40 px-2 py-0.5 border border-yellow-400/50">
                                "[ ENTER ]"
                            </span>
                        </button>

                        <div class="grid grid-cols-2 sm:grid-cols-4 gap-2 mt-2.5 font-pixel text-[10px]">
                            <button
                                type="button"
                                on:click=move |_| ui.profile_modal_open.set(true)
                                class="mc-btn-stone py-2 px-2 text-zinc-100 hover:text-white"
                            >
                                "DOSSIER [P]"
                            </button>
                            <a
                                href={resume_href.clone()}
                                download="Asish_Oliver_M_Resume.pdf"
                                class="mc-btn-stone py-2 px-2 text-sky-200 hover:text-white text-center"
                            >
                                "RESUME"
                            </a>
                            <a
                                href="/work"
                                class="mc-btn-stone py-2 px-2 text-emerald-200 hover:text-white text-center"
                            >
                                "2D LIST"
                            </a>
                            <a
                                href="/avatar"
                                class="mc-btn-stone py-2 px-2 text-amber-200 hover:text-white text-center"
                            >
                                "3D AVATAR"
                            </a>
                        </div>
                    </div>

                    <div class="grid grid-cols-1 sm:grid-cols-3 gap-2.5 w-full max-w-3xl text-left font-mono">
                        <div class="mc-gui-box p-2.5 flex items-center gap-3">
                            <img
                                src="/world/avatar/asish-race-engineer.png"
                                alt={avatar_alt.clone()}
                                width="48"
                                height="64"
                                class="w-12 h-16 object-contain bg-black/60 border border-zinc-700 shrink-0"
                            />
                            <div class="min-w-0 text-[11px]">
                                <div class="font-pixel text-[9px] text-amber-300 truncate">{profile_name.clone()}</div>
                                <div class="text-[10px] text-zinc-300 font-bold truncate">"VIT-AP University"</div>
                                <div class="text-[9px] text-zinc-400 truncate">"Trichy, Tamil Nadu"</div>
                            </div>
                        </div>
                        <div class="mc-gui-box p-2.5 text-[10px]">
                            <div class="text-cyan-300 font-bold border-b border-zinc-700 pb-1 mb-1">"MOTORSPORT SPEC #47"</div>
                            <div class="text-zinc-300 text-[9px]">"SPEED: SIMULATION DEMO"</div>
                            <div class="text-zinc-300 text-[9px]">"MODEL: FIXED-STEP 60 HZ"</div>
                        </div>
                        <div class="mc-gui-box p-2.5 text-[10px]">
                            <div class="text-amber-300 font-bold border-b border-zinc-700 pb-1 mb-1">"CAMPUS FACILITIES"</div>
                            <div class="text-zinc-300 text-[9px]">
                                {format!("{} engineering hubs across Bevy WebGL2 + Rapier3D", SITE_COUNTS.facilities)}
                            </div>
                        </div>
                    </div>
                </div>

                <footer class="relative z-10 flex flex-wrap items-center justify-between gap-2 pt-2 border-t border-white/10 text-[9px] font-mono text-zinc-400">
                    <span>"INDEPENDENT PORTFOLIO · NO OFFICIAL F1 AFFILIATION"</span>
                    <span class="text-amber-300">{profile_name.clone()}</span>
                </footer>
            </div>
        </Show>
    }
}
