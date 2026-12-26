use crate::components::world::audio_controls::WorldAudio;
use crate::components::world::bridge::{
    EYE_HEIGHT, InboundCommand, QualityTier, TimeOfDay, WorldUiState, dispatch_command,
    map_facility_to_station_id,
};
use crate::components::world::director_launcher::FrontierDirectorLauncher;
use crate::components::world::driving_hud::F1DrivingHUD;
use crate::components::world::experience_modal::{
    CinematicPresentationEngine, ExperienceSelectionModal,
};
use crate::components::world::f3_diagnostics::F3Diagnostics;
use crate::components::world::hotbar::WorldHotbar;
use crate::components::world::modal_frame::WorldModalFrame;
use crate::components::world::proof_inspector::EngineeringProofInspector;
use crate::components::world::station_modal::{StationModal, VisitorHud};
use crate::components::world::touch_controls::TouchControls;
use crate::components::world::world_map::WorldMap;
use crate::state::AppState;
use frontier_data::{FACILITIES, PROFILE_DATA, PROJECTS, SITE_ASSETS};
use leptos::prelude::*;

#[component]
pub fn WorldHUD(ui: WorldUiState) -> impl IntoView {
    let app_state = expect_context::<AppState>();

    let toggle_time = move |_| {
        let next = match ui.telemetry.get_untracked().time_of_day {
            TimeOfDay::Day => TimeOfDay::Sunset,
            TimeOfDay::Sunset => TimeOfDay::Night,
            TimeOfDay::Night => TimeOfDay::Day,
        };
        app_state.set_time_of_day(next.into());
        dispatch_command(InboundCommand::SetTimeOfDay(next));
    };

    let set_quality = move |q: QualityTier| {
        ui.quality.set(q);
        dispatch_command(InboundCommand::SetQuality(q));
    };

    let is_exploring = move || !ui.show_boot.get() && !ui.telemetry.get().drive.active;

    view! {
        <>
            <Show when=is_exploring>
                <div class="pointer-events-none fixed inset-0 z-30 flex flex-col justify-between p-3 md:p-5 select-none font-silkscreen text-xs">
                    {move || {
                        let t = ui.telemetry.get();
                        if t.perspective == crate::components::world::bridge::PerspectiveMode::FirstPerson
                            && t.mode == crate::components::world::bridge::WorldAppMode::Explore
                        {
                            view! { <div class="mc-crosshair"></div> }.into_any()
                        } else {
                            ().into_any()
                        }
                    }}

                    <div class="flex flex-wrap items-start justify-between gap-2 pt-20 sm:pt-7">
                        <div class="pointer-events-auto shrink-0 mc-panel-dark px-3.5 py-2.5 text-[11px] leading-relaxed text-zinc-300 max-w-[72vw] sm:max-w-none">
                            <div class="hidden sm:flex items-center gap-2 mb-1">
                                <span class="w-2 h-2 bg-emerald-400 inline-block"></span>
                                <span class="font-pixel text-[9px] text-amber-300 tracking-wider">
                                    "ASISH OLIVER M // WORLD"
                                </span>
                                <a href="/" class="ml-2 underline text-cyan-300 text-[9px]">"HOME"</a>
                            </div>
                            {move || {
                                let t = ui.telemetry.get();
                                view! {
                                    <>
                                        <div class="text-zinc-200 font-mono text-[10px]">
                                            {format!(
                                                "XYZ: {:.1} / {:.1} / {:.1}",
                                                t.x,
                                                t.y + EYE_HEIGHT,
                                                t.z
                                            )}
                                        </div>
                                        <div class="hidden sm:block text-zinc-400 text-[10px]">
                                            "Biome: "
                                            <span class="text-emerald-300">"Motorsport Island"</span>
                                        </div>
                                        <div class="text-zinc-400 text-[10px]">
                                            "Camera: "
                                            <span class="text-amber-300 font-bold uppercase">
                                                {t.perspective.label()}
                                            </span>
                                        </div>
                                    </>
                                }
                            }}
                            <div class="mt-1 pt-1 border-t border-zinc-800 text-[9px] hidden sm:flex items-center gap-1.5">
                                <span class="text-zinc-400 uppercase">"MISSION:"</span>
                                <span class="text-cyan-300 font-bold">
                                    {move || match ui.mission_step.get().as_str() {
                                        "DRIVE_OR_LOAD" => "1. Drive or Load Lap",
                                        "INGEST_PIPELINE" => "2. Telemetry Ingestion",
                                        "ANALYSE_FEATURES" => "3. AI Feature Extraction",
                                        "ENGINEERING_DECISION" => "4. What-If Decision",
                                        _ => "5. Frontier Twin Complete",
                                    }}
                                </span>
                            </div>
                        </div>

                        <div class="pointer-events-auto hidden sm:flex min-w-0 max-w-[66%] flex-col items-end gap-1.5 sm:pt-7">
                            <div class="flex flex-wrap justify-end items-center gap-1 bg-[#121418]/80 border border-[#323846] p-1">
                                <a
                                    href={SITE_ASSETS.resume_pdf}
                                    download="Asish_Oliver_M_Resume.pdf"
                                    class="mc-btn px-2 py-1 text-[10px] text-sky-300 hover:text-white font-bold whitespace-nowrap"
                                >
                                    "RESUME"
                                </a>
                                <button
                                    type="button"
                                    on:click=move |_| dispatch_command(InboundCommand::StartDroneTour)
                                    class="mc-btn px-2 py-1 text-[10px] text-red-300 hover:text-white font-bold whitespace-nowrap"
                                >
                                    "[T] TOUR"
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| ui.roleforge_modal_open.set(true)
                                    class="mc-btn px-2 py-1 text-[10px] text-amber-300 hover:text-white font-bold whitespace-nowrap"
                                >
                                    "ROLEFORGE"
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| ui.defense_modal_open.set(true)
                                    class="mc-btn px-2 py-1 text-[10px] text-rose-300 hover:text-white font-bold whitespace-nowrap"
                                >
                                    "DEFENSE"
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| ui.xray_modal_open.set(true)
                                    class="mc-btn px-2 py-1 text-[10px] text-cyan-300 hover:text-white font-bold whitespace-nowrap"
                                >
                                    "XRAY"
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| ui.multiverse_modal_open.set(true)
                                    class="mc-btn px-2 py-1 text-[10px] text-emerald-300 hover:text-white font-bold whitespace-nowrap"
                                >
                                    "MULTIVERSE"
                                </button>
                            </div>

                            <div class="flex flex-wrap justify-end items-center gap-1 bg-[#121418]/80 border border-[#323846] p-1">
                                <button
                                    type="button"
                                    on:click=move |_| dispatch_command(InboundCommand::TogglePerspective)
                                    class="mc-btn px-2 py-1 text-[10px] text-amber-300 hover:text-white whitespace-nowrap"
                                >
                                    {move || {
                                        let label = if ui.telemetry.get().perspective
                                            == crate::components::world::bridge::PerspectiveMode::FirstPerson
                                        {
                                            "1ST"
                                        } else {
                                            "3RD"
                                        };
                                        format!("[V] {label}")
                                    }}
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| ui.profile_modal_open.set(true)
                                    class="mc-btn px-2 py-1 text-[10px] text-amber-300 hover:text-white whitespace-nowrap"
                                >
                                    "PROFILE"
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| app_state.directory_open.set(true)
                                    class="mc-btn px-2 py-1 text-[10px] text-zinc-200 hover:text-white whitespace-nowrap"
                                >
                                    "[I] PROJECTS"
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| app_state.minimap_open.update(|v| *v = !*v)
                                    class="mc-btn px-2 py-1 text-[10px] text-zinc-200 hover:text-white whitespace-nowrap"
                                >
                                    "[M] MAP"
                                </button>
                                <button
                                    type="button"
                                    on:click=toggle_time
                                    class="mc-btn px-2 py-1 text-[10px] text-sky-200 hover:text-white whitespace-nowrap"
                                >
                                    {move || match ui.telemetry.get().time_of_day {
                                        TimeOfDay::Day => "DAY",
                                        TimeOfDay::Sunset => "DUSK",
                                        TimeOfDay::Night => "NIGHT",
                                    }}
                                </button>
                                <div class="mc-btn px-1.5 py-0.5 flex items-center gap-1">
                                    {[
                                        (QualityTier::High, "HIGH"),
                                        (QualityTier::Medium, "MED"),
                                        (QualityTier::Low, "LOW"),
                                    ]
                                        .into_iter()
                                        .map(|(tier, label)| {
                                            view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| set_quality(tier)
                                                    class=move || {
                                                        if ui.quality.get() == tier {
                                                            "px-1 py-0.5 text-[10px] text-purple-300 font-bold underline whitespace-nowrap"
                                                        } else {
                                                            "px-1 py-0.5 text-[10px] text-zinc-300 hover:text-white whitespace-nowrap"
                                                        }
                                                    }
                                                >
                                                    {label}
                                                </button>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                                <button
                                    type="button"
                                    on:click=move |_| app_state.show_performance_hud.update(|v| *v = !*v)
                                    class="mc-btn px-2 py-1 text-[10px] text-zinc-200 hover:text-white whitespace-nowrap"
                                >
                                    "[F3]"
                                </button>
                            </div>
                        </div>
                    </div>

                    {move || {
                        let t = ui.telemetry.get();
                        let Some(prompt) = t.station_prompt.clone().filter(|p| p.in_range) else {
                            return ().into_any();
                        };
                        let st_id = map_facility_to_station_id(&prompt.facility_id);
                        view! {
                            <div class="chrome-interaction-prompt pointer-events-auto">
                                <button
                                    type="button"
                                    on:click=move |_| ui.active_station_modal.set(Some(st_id.to_string()))
                                    class="mc-panel-dark border-2 border-amber-400 px-5 py-3 text-center cursor-pointer"
                                >
                                    <div class="font-pixel text-[10px] text-amber-300 mb-1">
                                        {prompt.prompt_label}
                                    </div>
                                    <div class="text-white text-xs uppercase font-bold">
                                        {prompt.facility_name}
                                    </div>
                                </button>
                            </div>
                        }
                        .into_any()
                    }}

                    <WorldHotbar ui=ui />
                </div>

                {move || {
                    let t = ui.telemetry.get();
                    if ui.is_gameplay_blocked_tracked(&app_state) {
                        return ().into_any();
                    }
                    let d_garage = (t.x - (-12.0)).hypot(t.z - (-8.0));
                    let d_ai = (t.x - 0.0).hypot(t.z - 24.0);
                    let d_tel = (t.x - 14.0).hypot(t.z - (-18.0));
                    let fac_id = t.station_prompt.as_ref().map(|p| p.facility_id.as_str()).unwrap_or("");
                    let nearby = if d_garage < 12.0 || fac_id == "garage" {
                        Some(("Race engineer / Garage", "The Drive", "Inspect Frontier-01 and run a timed lap.", "f1_car_inspect", true))
                    } else if d_ai < 9.0 || fac_id == "aiml" {
                        Some(("AI researcher / AI Lab", "AI lab", "Train and inspect deterministic ML models.", "ml_playground", false))
                    } else if d_tel < 9.0 || fac_id == "telemetry" {
                        Some(("Systems engineer / Telemetry", "Telemetry pipeline", "Inject and repair live ingestion faults.", "pipeline_observatory", false))
                    } else {
                        None
                    };
                    let Some((guide, title, desc, station, is_drive)) = nearby else {
                        return ().into_any();
                    };
                    view! {
                        <aside class="frontier-nearby pointer-events-auto" aria-label="Nearby engineering mission">
                            <small>{guide}</small>
                            <strong>{title}</strong>
                            <span>{desc}</span>
                            <button
                                type="button"
                                on:click=move |_| ui.active_station_modal.set(Some(station.to_string()))
                            >
                                {format!("Open {title}")}
                            </button>
                            {if is_drive {
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| ui.active_station_modal.set(Some(String::from("drive_debrief")))
                                    >
                                        "Review last lap"
                                    </button>
                                }
                                .into_any()
                            } else {
                                ().into_any()
                            }}
                        </aside>
                    }
                    .into_any()
                }}

                <WorldAudio ui=ui />
                <VisitorHud ui=ui />
            </Show>

            <Show when=move || ui.telemetry.get().drone_tour_active>
                <div class="fixed bottom-4 left-1/2 -translate-x-1/2 z-[75] pointer-events-auto mc-panel-dark px-5 py-3 border-2 border-red-500 flex items-center gap-3 font-mono text-xs">
                    <span class="text-red-400 font-bold">"DRONE TOUR BROADCAST ACTIVE"</span>
                    <button
                        type="button"
                        on:click=move |_| dispatch_command(InboundCommand::StopDroneTour)
                        class="mc-btn px-3 py-1 text-white"
                    >
                        "EXIT TOUR"
                    </button>
                </div>
            </Show>

            <TouchControls ui=ui />
            <F1DrivingHUD ui=ui />
            <F3Diagnostics ui=ui />
            <WorldMap ui=ui />
            <StationModal ui=ui />
            <FrontierDirectorLauncher ui=ui />
            <ExperienceSelectionModal ui=ui />
            <CinematicPresentationEngine ui=ui />
            <EngineeringProofInspector ui=ui />

            <Show when=move || app_state.directory_open.get()>
                <WorldModalFrame
                    aria_label="Project directory"
                    overlay_class="fixed inset-0 z-[95] flex items-center justify-center bg-black/85 p-4 font-mono text-xs"
                    panel_class="w-full max-w-4xl max-h-[85vh] overflow-y-auto mc-panel-dark border-2 border-[#7E8790] p-5 space-y-4"
                >
                        <div class="flex items-center justify-between border-b border-zinc-700 pb-2">
                            <h2 class="font-pixel text-sm text-white">{format!("CANONICAL PROJECTS ({})", PROJECTS.len())}</h2>
                            <button type="button" on:click=move |_| app_state.directory_open.set(false) class="mc-btn px-2 py-1">"X"</button>
                        </div>
                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                            {PROJECTS
                                .iter()
                                .map(|p| {
                                    view! {
                                        <div class="border border-zinc-700 bg-zinc-950 p-3 space-y-1.5">
                                            <div class="text-amber-300 font-bold">{p.title.clone()}</div>
                                            <p class="text-zinc-300 text-[11px]">{p.description.clone()}</p>
                                            <a href={format!("/work/{}", p.slug)} class="text-cyan-300 underline">"Open case study ->"</a>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                </WorldModalFrame>
            </Show>

            <Show when=move || ui.profile_modal_open.get()>
                <WorldModalFrame
                    aria_label="Engineer profile"
                    overlay_class="fixed inset-0 z-[96] flex items-center justify-center bg-black/85 p-4 font-mono text-xs"
                    panel_class="w-full max-w-xl mc-panel-dark border-2 border-[#7E8790] p-5 space-y-3"
                >
                        <div class="flex items-center justify-between border-b border-zinc-700 pb-2">
                            <h2 class="font-pixel text-sm text-amber-300">{PROFILE_DATA.name.clone()}</h2>
                            <button type="button" on:click=move |_| ui.profile_modal_open.set(false) class="mc-btn px-2 py-1">"X"</button>
                        </div>
                        <p class="text-zinc-200">{PROFILE_DATA.statement.clone()}</p>
                        <div class="flex flex-wrap gap-2">
                            <a href="/profile" class="mc-btn px-3 py-1.5 text-white">"Full Profile"</a>
                            <a href="/recruiter" class="mc-btn px-3 py-1.5 text-cyan-300">"Recruiter Brief"</a>
                            <a href={SITE_ASSETS.resume_pdf} download="Asish_Oliver_M_Resume.pdf" class="mc-btn-gold px-3 py-1.5 text-white">"Resume PDF"</a>
                        </div>
                </WorldModalFrame>
            </Show>

            <Show when=move || ui.roleforge_modal_open.get()>
                <WorldModalFrame
                    aria_label="RoleForge Proof Compiler"
                    overlay_class="fixed inset-0 z-[97] flex items-center justify-center bg-black/85 p-4 font-mono text-xs"
                    panel_class="w-full max-w-2xl mc-panel-dark border-2 border-amber-400 p-5 space-y-3"
                >
                        <div class="flex items-center justify-between border-b border-zinc-700 pb-2">
                            <h2 class="font-pixel text-sm text-amber-300">"ROLEFORGE // LIVING PROOF COMPILER"</h2>
                            <button type="button" on:click=move |_| ui.roleforge_modal_open.set(false) class="mc-btn px-2 py-1">"X"</button>
                        </div>
                        <p class="text-zinc-200">{format!("Maps role requirements across {} canonical systems and {} campus facilities.", PROJECTS.len(), FACILITIES.len())}</p>
                        <a href="/roleforge" class="inline-block mc-btn-gold px-4 py-2 text-white font-bold">"OPEN FULL ROLEFORGE WORKBENCH ->"</a>
                </WorldModalFrame>
            </Show>

            <Show when=move || ui.defense_modal_open.get()>
                <WorldModalFrame
                    aria_label="Defense Arena"
                    overlay_class="fixed inset-0 z-[97] flex items-center justify-center bg-black/85 p-4 font-mono text-xs"
                    panel_class="w-full max-w-2xl mc-panel-dark border-2 border-rose-500 p-5 space-y-3"
                >
                        <div class="flex items-center justify-between border-b border-zinc-700 pb-2">
                            <h2 class="font-pixel text-sm text-rose-300">"DEFENSE ARENA"</h2>
                            <button type="button" on:click=move |_| ui.defense_modal_open.set(false) class="mc-btn px-2 py-1">"X"</button>
                        </div>
                        <p class="text-zinc-200">"Stress-test architectural invariants, failure modes, and counterfactual trade-offs."</p>
                        <a href="/roleforge/defense" class="inline-block mc-btn-gold px-4 py-2 text-white font-bold">"OPEN FULL DEFENSE ARENA ->"</a>
                </WorldModalFrame>
            </Show>

            <Show when=move || ui.xray_modal_open.get()>
                <WorldModalFrame
                    aria_label="XRay Reality Engine"
                    overlay_class="fixed inset-0 z-[97] flex items-center justify-center bg-black/85 p-4 font-mono text-xs"
                    panel_class="w-full max-w-2xl mc-panel-dark border-2 border-cyan-400 p-5 space-y-3"
                >
                        <div class="flex items-center justify-between border-b border-zinc-700 pb-2">
                            <h2 class="font-pixel text-sm text-cyan-300">"X-RAY REALITY ENGINE"</h2>
                            <button type="button" on:click=move |_| ui.xray_modal_open.set(false) class="mc-btn px-2 py-1">"X"</button>
                        </div>
                        <p class="text-zinc-200">"Inspect live execution traces, hot-path latency budgets, and simulation invariants."</p>
                        <a href="/engineering/xray" class="inline-block mc-btn-gold px-4 py-2 text-white font-bold">"OPEN FULL X-RAY LAB ->"</a>
                </WorldModalFrame>
            </Show>

            <Show when=move || ui.multiverse_modal_open.get()>
                <WorldModalFrame
                    aria_label="Engineering Multiverse"
                    overlay_class="fixed inset-0 z-[97] flex items-center justify-center bg-black/85 p-4 font-mono text-xs"
                    panel_class="w-full max-w-2xl mc-panel-dark border-2 border-emerald-400 p-5 space-y-3"
                >
                        <div class="flex items-center justify-between border-b border-zinc-700 pb-2">
                            <h2 class="font-pixel text-sm text-emerald-300">"ENGINEERING MULTIVERSE"</h2>
                            <button type="button" on:click=move |_| ui.multiverse_modal_open.set(false) class="mc-btn px-2 py-1">"X"</button>
                        </div>
                        <p class="text-zinc-200">"Compare parallel architecture variants under changing latency, compute, and data constraints."</p>
                        <a href="/multiverse" class="inline-block mc-btn-gold px-4 py-2 text-white font-bold">"OPEN FULL MULTIVERSE ->"</a>
                </WorldModalFrame>
            </Show>
        </>
    }
}
