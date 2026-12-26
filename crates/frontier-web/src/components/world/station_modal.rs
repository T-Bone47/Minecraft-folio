use crate::components::world::bridge::{
    InboundCommand, VisitorTourStatus, WorldUiState, dispatch_command, focus_world_canvas,
};
use crate::components::world::modal_frame::WorldModalFrame;
use frontier_core::digital_twin::{
    LapRecord, PRESET_SCENARIOS, perform_complete_lap_analysis, simulate_what_if_scenario,
};
use frontier_core::drive::generate_reference;
use frontier_core::garage::{
    DEFAULT_SETUP_PARAMETERS, GARAGE_CIRCUITS, SETUP_PRESETS, VehicleSetupParameters,
    simulate_vehicle_setup,
};
use frontier_core::ml::{DatasetId, ModelId, run_experiment};
use frontier_core::pipeline::{FaultId, PIPELINE_STAGES, RepairId, run_pipeline};
use frontier_core::strategy::TireCompound;
use frontier_core::visitor::{JourneyId, TourLength, guide_text, journeys, tour_route};
use frontier_data::{FACILITIES, PROFILE_DATA, PROJECT_EXHIBITS, SITE_ASSETS};
use leptos::prelude::*;

#[cfg(target_arch = "wasm32")]
fn clear_replay_timeout(timeout_handle: RwSignal<Option<i32>>) {
    if let Some(id) = timeout_handle.try_get_untracked().flatten() {
        if let Some(win) = web_sys::window() {
            win.clear_timeout_with_handle(id);
        }
        let _ = timeout_handle.try_set(None);
    }
}

#[cfg(target_arch = "wasm32")]
fn schedule_replay_step(
    playing: RwSignal<bool>,
    index: RwSignal<usize>,
    speed: RwSignal<f32>,
    max_len: usize,
    tick_gen: RwSignal<u64>,
    timeout_handle: RwSignal<Option<i32>>,
    expected_gen: u64,
) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    clear_replay_timeout(timeout_handle);
    let delay_ms = (100.0 / speed.try_get_untracked().unwrap_or(1.0).max(0.5)).round() as i32;
    let cb = Closure::once_into_js(move || {
        let _ = timeout_handle.try_set(None);
        if tick_gen.try_get_untracked() != Some(expected_gen) {
            return;
        }
        if !playing.try_get_untracked().unwrap_or(false) {
            return;
        }
        let next = index.try_get_untracked().unwrap_or(0) + 1;
        if next >= max_len {
            let _ = playing.try_set(false);
            return;
        }
        let _ = index.try_set(next);
        schedule_replay_step(
            playing,
            index,
            speed,
            max_len,
            tick_gen,
            timeout_handle,
            expected_gen,
        );
    });
    if let Some(win) = web_sys::window()
        && let Ok(id) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            delay_ms,
        )
    {
        let _ = timeout_handle.try_set(Some(id));
    }
}

#[component]
fn LapReplayView(lap: LapRecord) -> impl IntoView {
    let samples = StoredValue::new(lap.samples.clone());
    let sample_len = lap.samples.len().max(1);
    let index = RwSignal::new(0_usize);
    let playing = RwSignal::new(false);
    let speed = RwSignal::new(1.0_f32);
    let tick_gen = RwSignal::new(0_u64);
    let timeout_handle = RwSignal::new(None::<i32>);

    #[cfg(target_arch = "wasm32")]
    on_cleanup(move || {
        let _ = tick_gen.try_update(|g| *g = g.wrapping_add(1));
        let _ = playing.try_set(false);
        clear_replay_timeout(timeout_handle);
    });

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (tick_gen, timeout_handle);

    let toggle_play = move |_| {
        let next = !playing.get_untracked();
        playing.set(next);
        let next_gen = tick_gen.get_untracked().wrapping_add(1);
        tick_gen.set(next_gen);
        #[cfg(target_arch = "wasm32")]
        clear_replay_timeout(timeout_handle);
        if next {
            if index.get_untracked() + 1 >= sample_len {
                index.set(0);
            }
            #[cfg(target_arch = "wasm32")]
            schedule_replay_step(
                playing,
                index,
                speed,
                sample_len,
                tick_gen,
                timeout_handle,
                next_gen,
            );
        }
    };

    let speed_polyline = samples.with_value(|list| {
        list.iter()
            .map(|s| {
                format!(
                    "{:.1},{:.1}",
                    s.lap_progress * 600.0,
                    90.0 - (s.speed.abs() / 22.0) * 80.0
                )
            })
            .collect::<Vec<_>>()
            .join(" ")
    });

    view! {
        <div class="bg-zinc-950/90 border border-zinc-700 p-4 text-zinc-100 font-mono text-xs space-y-3">
            <div class="flex flex-wrap items-center justify-between gap-2 border-b border-zinc-800 pb-2">
                <span class="text-cyan-300 font-bold uppercase">"SYNCHRONIZED TELEMETRY REPLAY // 10 HZ"</span>
                <span class="text-zinc-400">{format!("{} SAMPLES", sample_len)}</span>
            </div>

            {move || {
                let idx = index.get().min(sample_len - 1);
                let cur = samples.with_value(|list| list.get(idx).cloned());
                let (cx, cz, speed_kmh, sim_t, prog, throttle, brake) = match cur {
                    Some(s) => (s.x, s.z, s.speed.abs() * 3.6, s.timestamp, s.lap_progress, s.throttle, s.brake),
                    None => (-45.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
                };
                view! {
                    <div class="grid grid-cols-1 md:grid-cols-2 gap-3 items-center">
                        <svg viewBox="-60 -60 120 120" class="w-40 h-40 mx-auto bg-black/60 border border-zinc-800" role="img" aria-label="2D Track Overhead Map">
                            <circle cx="0" cy="0" r="45" fill="none" stroke="#444b58" stroke-width="5" />
                            <line x1="-50" y1="0" x2="-40" y2="0" stroke="#f59e0b" stroke-width="2" />
                            <circle cx={cx} cy={cz} r="3.2" fill="#f59e0b" stroke="#ffffff" stroke-width="1" />
                        </svg>
                        <div class="space-y-1.5 bg-black/60 border border-zinc-800 p-3">
                            <div class="text-lg font-bold text-white">{format!("{speed_kmh:.1} KM/H")}</div>
                            <div class="text-amber-300">{format!("SIM TIME: {sim_t:.2}s")}</div>
                            <div class="text-emerald-300">{format!("THROTTLE: {:.0}%", throttle * 100.0)}</div>
                            <div class="text-rose-300">{format!("BRAKE: {:.0}%", brake * 100.0)}</div>
                        </div>
                    </div>
                    <svg viewBox="0 0 600 100" preserveAspectRatio="none" class="w-full h-24 bg-black/50 border border-zinc-800">
                        <polyline points={speed_polyline.clone()} fill="none" stroke="#f59e0b" stroke-width="2" />
                        <line x1={prog * 600.0} y1="0" x2={prog * 600.0} y2="100" stroke="#38bdf8" stroke-width="2" />
                    </svg>
                }
            }}

            <div class="flex flex-wrap items-center gap-2 bg-zinc-900/60 p-2 border border-zinc-800">
                <button
                    type="button"
                    on:click=toggle_play
                    class="px-3 py-1 bg-cyan-600 hover:bg-cyan-500 text-black font-bold"
                >
                    {move || if playing.get() { "Pause replay" } else { "Play replay" }}
                </button>
                <button
                    type="button"
                    on:click=move |_| {
                        playing.set(false);
                        index.set(0);
                    }
                    class="px-2 py-1 bg-zinc-800 text-zinc-200"
                >
                    "Restart"
                </button>
                {[0.5_f32, 1.0, 2.0]
                    .into_iter()
                    .map(|sp| {
                        view! {
                            <button
                                type="button"
                                on:click=move |_| speed.set(sp)
                                class=move || {
                                    if (speed.get() - sp).abs() < 0.01 {
                                        "px-2 py-1 bg-cyan-500 text-black font-bold"
                                    } else {
                                        "px-2 py-1 bg-zinc-950 text-zinc-400"
                                    }
                                }
                            >
                                {format!("{sp}x")}
                            </button>
                        }
                    })
                    .collect_view()}
                <input
                    type="range"
                    min="0"
                    max={sample_len - 1}
                    prop:value=move || index.get().to_string()
                    on:input=move |ev| {
                        playing.set(false);
                        if let Ok(v) = event_target_value(&ev).parse::<usize>() {
                            index.set(v.min(sample_len - 1));
                        }
                    }
                    class="flex-1 min-w-[140px]"
                    aria-label="Replay time"
                />
                <span class="text-[10px] text-zinc-400">
                    {move || format!("{} / {sample_len}", index.get() + 1)}
                </span>
            </div>
        </div>
    }
}

#[component]
fn DriveDebriefPanel(ui: WorldUiState) -> impl IntoView {
    let selected_scenario = RwSignal::new(Option::<usize>::None);
    let reference = generate_reference();
    let ref_record = frontier_core::digital_twin::create_lap_record(
        &reference.state,
        &reference.samples,
        reference.source,
        None,
        None,
    );

    view! {
        {move || {
            let Some(active) = ui.active_lap.get() else {
                return view! {
                    <div class="p-4 text-zinc-200 font-mono text-xs space-y-3">
                        <p class="text-amber-300 font-bold uppercase">
                            "NO TIMED SIMULATOR LAP RECORDED IN CURRENT SESSION."
                        </p>
                        <p>"Drive through all 4 timing gates in The Drive or load the bundled reference telemetry."</p>
                        <div class="flex flex-wrap gap-2">
                            <button
                                type="button"
                                on:click=move |_| ui.load_bundled_reference_lap()
                                class="px-4 py-2 bg-cyan-600 hover:bg-cyan-500 text-black font-bold uppercase"
                            >
                                "LOAD BUNDLED BENCHMARK TELEMETRY"
                            </button>
                            <button
                                type="button"
                                on:click=move |_| {
                                    ui.active_station_modal.set(None);
                                    dispatch_command(InboundCommand::StartDrive);
                                    focus_world_canvas();
                                }
                                class="px-4 py-2 bg-[#D71D35] text-white font-bold uppercase"
                            >
                                "START THE DRIVE"
                            </button>
                        </div>
                    </div>
                }
                .into_any();
            };

            let analysis = perform_complete_lap_analysis(&active, &ref_record);
            let scenario_res = selected_scenario
                .get()
                .and_then(|idx| PRESET_SCENARIOS.get(idx))
                .map(|cfg| simulate_what_if_scenario(&active, cfg, None, None));
            let active_time = active.state.time;
            let ref_time = ref_record.state.time;
            let top_speed = active.summary.top_speed_kmh;
            let samples_count = active.samples.len();

            view! {
                <div class="space-y-4 font-mono text-xs text-zinc-200 p-4">
                    <div class="flex flex-wrap items-center justify-between gap-2 border-b border-zinc-700 pb-2">
                        <h3 class="text-sm font-bold text-white uppercase">
                            "TIMED LAP VALIDATED // 4 ORDERED SECTORS"
                        </h3>
                        <span class="px-2 py-0.5 text-[10px] bg-zinc-800 border border-zinc-600 text-amber-300">
                            {active.provenance_label.clone()}
                        </span>
                    </div>

                    <div class="grid grid-cols-2 sm:grid-cols-4 gap-2">
                        <div class="bg-zinc-950 p-2.5 border border-zinc-700">
                            <div class="text-[10px] text-zinc-400">"YOUR LAP TIME"</div>
                            <div class="text-lg font-bold text-amber-300">{format!("{active_time:.3}s")}</div>
                        </div>
                        <div class="bg-zinc-950 p-2.5 border border-zinc-700">
                            <div class="text-[10px] text-zinc-400">"REFERENCE TIME"</div>
                            <div class="text-lg font-bold text-cyan-300">{format!("{ref_time:.3}s")}</div>
                        </div>
                        <div class="bg-zinc-950 p-2.5 border border-zinc-700">
                            <div class="text-[10px] text-zinc-400">"LAP DELTA"</div>
                            <div class="text-lg font-bold text-white">{format!("{:+.3}s", analysis.total_delta_s)}</div>
                        </div>
                        <div class="bg-zinc-950 p-2.5 border border-zinc-700">
                            <div class="text-[10px] text-zinc-400">"TOP VELOCITY"</div>
                            <div class="text-lg font-bold text-white">{format!("{top_speed:.1} KM/H")}</div>
                        </div>
                    </div>

                    <LapReplayView lap=active.clone() />

                    <div>
                        <h4 class="text-[11px] font-bold text-cyan-300 uppercase mb-2">"SECTOR TIMING BREAKDOWN"</h4>
                        <table class="w-full text-left border border-zinc-700 bg-zinc-950">
                            <thead class="bg-zinc-900 text-zinc-400 text-[10px]">
                                <tr>
                                    <th class="p-2 border-b border-zinc-700">"SECTOR"</th>
                                    <th class="p-2 border-b border-zinc-700">"YOU (S)"</th>
                                    <th class="p-2 border-b border-zinc-700">"REF (S)"</th>
                                    <th class="p-2 border-b border-zinc-700">"DELTA"</th>
                                    <th class="p-2 border-b border-zinc-700">"STATUS"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {analysis
                                    .sectors
                                    .into_iter()
                                    .map(|sec| {
                                        view! {
                                            <tr class="border-b border-zinc-800">
                                                <td class="p-2 font-bold text-zinc-200">{format!("SECTOR {}", sec.sector_number)}</td>
                                                <td class="p-2 text-white">{format!("{:.3}", sec.visitor_time_s)}</td>
                                                <td class="p-2 text-cyan-300">{format!("{:.3}", sec.reference_time_s)}</td>
                                                <td class="p-2">{format!("{:+.3}s", sec.delta_s)}</td>
                                                <td class="p-2 uppercase">{format!("{:?}", sec.status)}</td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>

                    <div class="space-y-2 bg-zinc-950 border border-zinc-700 p-3">
                        <div class="text-[11px] font-bold text-purple-300 uppercase">"RACE ENGINEERING WHAT-IF SCENARIOS"</div>
                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
                            {PRESET_SCENARIOS
                                .iter()
                                .enumerate()
                                .map(|(idx, sc)| {
                                    view! {
                                        <button
                                            type="button"
                                            on:click=move |_| selected_scenario.set(Some(idx))
                                            class="p-2 text-left border border-zinc-700 bg-zinc-900 hover:border-purple-400"
                                        >
                                            <div class="font-bold text-purple-200 text-[10px]">{sc.name.clone()}</div>
                                            <div class="text-[10px] text-zinc-400">{sc.description.clone()}</div>
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                        {scenario_res.map(|res| {
                            view! {
                                <div class="p-2.5 border border-purple-500/40 bg-purple-950/30 text-[11px]">
                                    <div class="font-bold text-white">{format!("{} -> {:.3}s ({:+.3}s)", res.scenario_name, res.predicted_lap_time_s, res.delta_s)}</div>
                                    <div class="text-zinc-300">{format!("Verdict: {:?}", res.recommendation_verdict)}</div>
                                </div>
                            }
                        })}
                    </div>

                    <div class="flex flex-wrap items-center justify-between gap-2 pt-2 border-t border-zinc-700">
                        <div class="flex flex-wrap items-center gap-2">
                            <button
                                type="button"
                                on:click=move |_| {
                                    ui.mission_drive_status.set(String::from("completed"));
                                    ui.mission_step.set(String::from("INGEST_PIPELINE"));
                                }
                                class="px-3 py-1.5 bg-emerald-600 hover:bg-emerald-500 text-black font-bold"
                            >
                                "Review comparison"
                            </button>
                            <span class="px-2 py-1 border border-zinc-700 bg-zinc-900 text-zinc-300">
                                {move || format!("{samples_count} samples · mission: {}", ui.mission_drive_status.get())}
                            </span>
                        </div>
                        <a href="/work/racemind-ai" class="text-cyan-300 hover:underline">"RaceMind-AI Evidence ->"</a>
                    </div>
                </div>
            }
            .into_any()
        }}
    }
}

#[component]
fn VisitorCenterPanel(ui: WorldUiState) -> impl IntoView {
    let tab = RwSignal::new(String::from("journey"));
    let selected_proj = RwSignal::new(
        PROJECT_EXHIBITS
            .first()
            .map(|p| p.id.clone())
            .unwrap_or_default(),
    );
    let personas: &[(JourneyId, &str)] = &[
        (JourneyId::Recruiter, "recruiter"),
        (JourneyId::Developer, "developer"),
        (JourneyId::Aiml, "aiml"),
        (JourneyId::Enthusiast, "enthusiast"),
        (JourneyId::Explorer, "explorer"),
    ];

    view! {
        <div class="visitor-center p-4 space-y-4 font-mono text-xs">
            <div class="flex flex-wrap gap-2">
                {[("journey", "Journeys"), ("exhibits", "Project exhibits"), ("guides", "Field guides")]
                    .into_iter()
                    .map(|(k, lbl)| {
                        let ks = k.to_string();
                        let kc = ks.clone();
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || if tab.get() == kc { "true" } else { "false" }
                                on:click=move |_| tab.set(ks.clone())
                            >
                                {lbl}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            {move || match tab.get().as_str() {
                "exhibits" => {
                    let sel = selected_proj.get();
                    let ex = PROJECT_EXHIBITS
                        .iter()
                        .find(|p| p.id == sel)
                        .or_else(|| PROJECT_EXHIBITS.first());
                    view! {
                        <div class="space-y-3">
                            <select
                                prop:value=move || selected_proj.get()
                                on:change=move |ev| selected_proj.set(event_target_value(&ev))
                            >
                                {PROJECT_EXHIBITS
                                    .iter()
                                    .map(|p| {
                                        view! { <option value={p.id.clone()}>{p.evidence.name.clone()}</option> }
                                    })
                                    .collect_view()}
                            </select>
                            {ex.map(|p| {
                                view! {
                                    <div class="space-y-2 border border-zinc-700 bg-zinc-950 p-3">
                                        <h3 class="font-bold text-white">{p.evidence.name.clone()}</h3>
                                        <p class="text-zinc-300">{p.evidence.problem.clone()}</p>
                                        <p class="text-cyan-200">{p.evidence.architecture.clone()}</p>
                                        <p class="text-amber-200">{p.evidence.implementation.clone()}</p>
                                    </div>
                                }
                            })}
                        </div>
                    }
                    .into_any()
                }
                "guides" => view! {
                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
                        {guide_text()
                            .iter()
                            .map(|(id, g)| {
                                let fid = (*id).to_string();
                                view! {
                                    <div class="border border-zinc-700 bg-zinc-950 p-3 space-y-1">
                                        <div class="font-bold text-amber-300">{g.name}</div>
                                        <p class="text-zinc-300 text-[11px]">{g.intro}</p>
                                        <button
                                            type="button"
                                            on:click=move |_| {
                                                ui.active_station_modal.set(None);
                                                dispatch_command(InboundCommand::FlyToFacility(fid.clone()));
                                            }
                                        >
                                            "Travel to entrance"
                                        </button>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>
                }
                .into_any(),
                _ => {
                    let all_j = journeys();
                    let cur = ui.visitor_journey.get();
                    let cur_key = match cur {
                        JourneyId::Recruiter => "recruiter",
                        JourneyId::Developer => "developer",
                        JourneyId::Aiml => "aiml",
                        JourneyId::Enthusiast => "enthusiast",
                        JourneyId::Explorer => "explorer",
                    };
                    let spec = all_j.get(cur_key);
                    view! {
                        <div class="space-y-3">
                            <div class="flex flex-wrap gap-2">
                                {personas
                                    .iter()
                                    .map(|(pid, key)| {
                                        let label = all_j
                                            .get(key)
                                            .map(|s| s.name)
                                            .unwrap_or(key);
                                        let pid_val = *pid;
                                        view! {
                                            <button
                                                type="button"
                                                aria-pressed=move || if ui.visitor_journey.get() == pid_val { "true" } else { "false" }
                                                on:click=move |_| ui.visitor_journey.set(pid_val)
                                            >
                                                {label}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                            {spec.map(|sp| {
                                view! {
                                    <div class="border border-zinc-700 bg-zinc-950 p-3 space-y-2">
                                        <h3 class="text-white font-bold">{sp.name}</h3>
                                        <p class="text-zinc-300">{sp.description}</p>
                                        <button
                                            type="button"
                                            on:click=move |_| {
                                                ui.visitor_length.set(TourLength::Short);
                                                ui.visitor_index.set(0);
                                                ui.visitor_status.set(VisitorTourStatus::Active);
                                                ui.active_station_modal.set(None);
                                            }
                                        >
                                            "Start short tour"
                                        </button>
                                    </div>
                                }
                            })}
                        </div>
                    }
                    .into_any()
                }
            }}
        </div>
    }
}

#[component]
pub fn VisitorHud(ui: WorldUiState) -> impl IntoView {
    view! {
        <Show when=move || !ui.show_boot.get() && !ui.telemetry.get().drive.active && ui.active_station_modal.get().is_none()>
            <aside class="visitor-hud pointer-events-auto" aria-label="Campus field guide HUD">
                <button
                    type="button"
                    on:click=move |_| ui.active_station_modal.set(Some(String::from("visitor_center")))
                >
                    "Campus field guide"
                </button>
                {move || match ui.visitor_status.get() {
                    VisitorTourStatus::Active => {
                        let route = tour_route(ui.visitor_journey.get(), ui.visitor_length.get());
                        let idx = ui.visitor_index.get().min(route.len().saturating_sub(1));
                        let target_id = route.get(idx).copied().unwrap_or("garage");
                        let name = FACILITIES
                            .iter()
                            .find(|f| f.id == target_id)
                            .map(|f| f.name.clone())
                            .unwrap_or_else(|| target_id.to_string());
                        let target_go = target_id.to_string();
                        let len = route.len();
                        view! {
                            <>
                                <span>{format!("{}/{} · {name}", idx + 1, len)}</span>
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        ui.active_facility_id.set(Some(target_go.clone()));
                                        dispatch_command(InboundCommand::FlyToFacility(target_go.clone()));
                                    }
                                >
                                    "Quick travel"
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        if idx + 1 >= len {
                                            ui.visitor_status.set(VisitorTourStatus::Completed);
                                        } else {
                                            ui.visitor_index.set(idx + 1);
                                        }
                                    }
                                >
                                    "Confirm visit"
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| ui.visitor_status.set(VisitorTourStatus::Paused)
                                >
                                    "Pause"
                                </button>
                            </>
                        }
                        .into_any()
                    }
                    VisitorTourStatus::Paused => view! {
                        <button
                            type="button"
                            on:click=move |_| ui.visitor_status.set(VisitorTourStatus::Active)
                        >
                            "Resume tour"
                        </button>
                    }
                    .into_any(),
                    VisitorTourStatus::Completed => view! {
                        <span>"Tour complete · keep exploring"</span>
                    }
                    .into_any(),
                    VisitorTourStatus::Idle => ().into_any(),
                }}
            </aside>
        </Show>
    }
}

pub fn resolve_lap_sim_setup(aero: &str) -> VehicleSetupParameters {
    match aero {
        "low" => SETUP_PRESETS
            .iter()
            .find(|p| p.id == "monza_skinny_wing")
            .map(|p| p.setup.clone())
            .unwrap_or_else(|| DEFAULT_SETUP_PARAMETERS.clone()),
        "high" => SETUP_PRESETS
            .iter()
            .find(|p| p.id == "monaco_max_downforce")
            .map(|p| p.setup.clone())
            .unwrap_or_else(|| DEFAULT_SETUP_PARAMETERS.clone()),
        _ => DEFAULT_SETUP_PARAMETERS.clone(),
    }
}

#[component]
pub fn StationModal(ui: WorldUiState) -> impl IntoView {
    let fault = RwSignal::new(FaultId::Duplicates);
    let repair = RwSignal::new(RepairId::None);
    let ml_ds = RwSignal::new(DatasetId::Classification);
    let ml_model = RwSignal::new(ModelId::Linear);
    let aero = RwSignal::new(String::from("high"));
    let tyre = RwSignal::new(String::from("soft"));

    view! {
        <Show when=move || ui.active_station_modal.get().is_some()>
            {move || {
                let station_id = ui.active_station_modal.get().unwrap_or_default();
                let title = match station_id.as_str() {
                    "f1_car_inspect" => "Race Engineering Garage // Frontier-01",
                    "drive_debrief" => "The Drive / Engineering debrief",
                    "pipeline_observatory" => "The System / Telemetry incident",
                    "ml_playground" => "The Experiment / AI laboratory",
                    "lap_simulator" => "Simulation Lab // Lap-Time Solver",
                    "race_strategy" => "Operations HQ // Race Strategy",
                    "hq_profile" => "Engineering HQ // Profile & Dossier",
                    "visitor_center" => "Campus field guide",
                    _ => "Engineering Field Station",
                };

                let body = match station_id.as_str() {
                    "f1_car_inspect" => view! {
                        <div class="p-5 space-y-4 font-mono text-xs text-zinc-200">
                            <p class="text-zinc-300 leading-relaxed">
                                "Inspect the Frontier-01 single-seater and enter the fixed-step 60 Hz circuit simulator. Complete all 4 timing gates to trigger the Digital Twin lap debrief and replay."
                            </p>
                            <div class="flex flex-wrap gap-2">
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        ui.active_station_modal.set(None);
                                        dispatch_command(InboundCommand::StartDrive);
                                        focus_world_canvas();
                                    }
                                    class="px-5 py-2.5 bg-[#D71D35] hover:bg-[#b01428] text-white font-bold uppercase"
                                >
                                    "START THE DRIVE"
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        ui.load_bundled_reference_lap();
                                        ui.active_station_modal.set(Some(String::from("drive_debrief")));
                                    }
                                    class="px-4 py-2.5 border border-zinc-600 text-cyan-300"
                                >
                                    "REVIEW BENCHMARK TELEMETRY"
                                </button>
                            </div>
                        </div>
                    }
                    .into_any(),
                    "drive_debrief" => view! { <DriveDebriefPanel ui=ui /> }.into_any(),
                    "pipeline_observatory" => view! {
                        <div class="p-4 space-y-3 font-mono text-xs text-zinc-200">
                            <div class="flex flex-wrap gap-1.5">
                                {PIPELINE_STAGES
                                    .iter()
                                    .map(|st| {
                                        view! {
                                            <span class="px-2 py-1 bg-zinc-900 border border-zinc-700 text-[10px]">{*st}</span>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                            <div class="flex flex-wrap gap-2">
                                <button type="button" on:click=move |_| fault.set(FaultId::Duplicates)>"Fault: Duplicates"</button>
                                <button type="button" on:click=move |_| fault.set(FaultId::Malformed)>"Fault: Malformed"</button>
                                <button type="button" on:click=move |_| repair.set(RepairId::None)>"No repair"</button>
                                <button type="button" on:click=move |_| repair.set(RepairId::Deduplicate)>"Apply Deduplicate"</button>
                                <button type="button" on:click=move |_| repair.set(RepairId::Quarantine)>"Apply Quarantine"</button>
                            </div>
                            {move || {
                                let res = run_pipeline(fault.get(), repair.get());
                                view! {
                                    <div class="bg-zinc-950 border border-zinc-700 p-3 space-y-1">
                                        <div>{format!("Processed: {} | Rejected: {} | Backlog: {} | Recovered: {}", res.processed, res.rejected, res.backlog, res.recovered)}</div>
                                        <div>{format!("Latency: {:.1} ms | Throughput: {:.1} ev/s", res.latency, res.throughput)}</div>
                                        <a href="/telemetry" class="text-cyan-300 underline">"Open full telemetry observatory ->"</a>
                                    </div>
                                }
                            }}
                        </div>
                    }
                    .into_any(),
                    "ml_playground" => view! {
                        <div class="p-4 space-y-3 font-mono text-xs text-zinc-200">
                            <div class="flex flex-wrap gap-2">
                                <button type="button" on:click=move |_| { ml_ds.set(DatasetId::Classification); ml_model.set(ModelId::Linear); }>"Classification"</button>
                                <button type="button" on:click=move |_| { ml_ds.set(DatasetId::Regression); ml_model.set(ModelId::Linear); }>"Regression"</button>
                                <button type="button" on:click=move |_| ml_model.set(ModelId::Linear)>"Linear"</button>
                                <button type="button" on:click=move |_| ml_model.set(ModelId::Stump)>"Decision Stump"</button>
                            </div>
                            {move || {
                                let outcome = run_experiment(ml_ds.get(), ml_model.get(), 80, 0.05);
                                match outcome {
                                    Ok(res) => view! {
                                        <div class="bg-zinc-950 border border-zinc-700 p-3 space-y-1">
                                            <div class="text-emerald-300 font-bold">{res.dataset.name.clone()}</div>
                                            {res.metrics
                                                .into_iter()
                                                .map(|(k, v)| view! { <div>{format!("{k}: {v:.4}")}</div> })
                                                .collect_view()}
                                        </div>
                                    }
                                    .into_any(),
                                    Err(err) => view! {
                                        <div class="bg-rose-950/60 border border-rose-500/50 p-3 text-rose-200">{err}</div>
                                    }
                                    .into_any(),
                                }
                            }}
                        </div>
                    }
                    .into_any(),
                    "lap_simulator" => view! {
                        <div class="p-4 space-y-3 font-mono text-xs text-zinc-200">
                            <div class="flex flex-wrap gap-2">
                                {["low", "med", "high"]
                                    .into_iter()
                                    .map(|a| {
                                        let a_str = a.to_string();
                                        view! {
                                            <button type="button" on:click=move |_| aero.set(a_str.clone())>
                                                {format!("Aero: {a}")}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                                {["soft", "med", "hard"]
                                    .into_iter()
                                    .map(|ty| {
                                        let t_str = ty.to_string();
                                        view! {
                                            <button type="button" on:click=move |_| tyre.set(t_str.clone())>
                                                {format!("Tyre: {ty}")}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                            {move || {
                                let params = resolve_lap_sim_setup(aero.get().as_str());
                                let compound = match tyre.get().as_str() {
                                    "soft" => TireCompound::Soft,
                                    "hard" => TireCompound::Hard,
                                    _ => TireCompound::Medium,
                                };
                                let circuit = &GARAGE_CIRCUITS[0];
                                let sim = simulate_vehicle_setup(&params, circuit);
                                let est_lap = sim.simulated_lap_time_sec + compound.physics().pace_offset_sec;
                                view! {
                                    <div class="bg-zinc-950 border border-zinc-700 p-3 space-y-1">
                                        <div class="text-lg font-bold text-amber-300">
                                            {format!("EST. LAP ({}): {est_lap:.3}s", circuit.name)}
                                        </div>
                                        <div class="text-[10px] text-zinc-300">
                                            {format!("Vmax: {} km/h | L/D: {:.2} | Pace offset: {:+.2}s", sim.top_speed_kmh, sim.aero_efficiency_ld, compound.physics().pace_offset_sec)}
                                        </div>
                                        <a href="/garage" class="text-cyan-300 underline">"Open full F1 Garage setup bench ->"</a>
                                    </div>
                                }
                            }}
                        </div>
                    }
                    .into_any(),
                    "hq_profile" => {
                        let p = &*PROFILE_DATA;
                        view! {
                            <div class="p-4 space-y-3 font-mono text-xs text-zinc-200">
                                <h3 class="text-base font-bold text-white">{p.name.clone()}</h3>
                                <p class="text-zinc-300">{p.statement.clone()}</p>
                                <div class="flex flex-wrap gap-2">
                                    <a href="/profile" class="px-3 py-1.5 border border-zinc-600 text-white">"Full Profile"</a>
                                    <a href="/recruiter" class="px-3 py-1.5 border border-cyan-500 text-cyan-300">"Recruiter Brief"</a>
                                    <a href={SITE_ASSETS.resume_pdf} download="Asish_Oliver_M_Resume.pdf" class="px-3 py-1.5 bg-[#0284c7] text-white font-bold">"Resume PDF"</a>
                                </div>
                            </div>
                        }
                        .into_any()
                    }
                    "visitor_center" => view! { <VisitorCenterPanel ui=ui /> }.into_any(),
                    _ => view! {
                        <div class="p-4 space-y-3 font-mono text-xs text-zinc-200">
                            <p>{format!("Engineering station '{station_id}' ready.")}</p>
                            <div class="flex flex-wrap gap-2">
                                <a href="/strategy" class="px-3 py-1.5 border border-zinc-600 text-cyan-300">"Race Strategy ->"</a>
                                <a href="/handoff" class="px-3 py-1.5 border border-zinc-600 text-amber-300">"Frontier Handoff ->"</a>
                                <a href="/work" class="px-3 py-1.5 border border-zinc-600 text-emerald-300">"All Projects ->"</a>
                            </div>
                        </div>
                    }
                    .into_any(),
                };

                view! {
                    <WorldModalFrame
                        aria_label={title}
                        overlay_class="frontier-backdrop fixed inset-0 z-[105] flex items-center justify-center bg-black/80 p-3"
                        panel_class="frontier-station w-full max-w-4xl max-h-[90vh] overflow-y-auto border-2 border-[#7E8790] shadow-2xl"
                    >
                            <header class="flex items-center justify-between px-4 py-3 border-b border-[#7E8790]">
                                <div>
                                    <small class="text-[10px] font-mono text-zinc-400">"ASISH / ENGINEERING FIELD STATION"</small>
                                    <h2 class="text-base font-bold text-white">{title}</h2>
                                </div>
                                <button
                                    type="button"
                                    on:click=move |_| ui.active_station_modal.set(None)
                                    aria-label="Close station"
                                    class="px-2.5 py-1 border border-zinc-600"
                                >
                                    "X"
                                </button>
                            </header>
                            {body}
                    </WorldModalFrame>
                }
            }}
        </Show>
    }
}
