use crate::components::world::audio_controls::AudioControls;
use crate::components::world::bridge::{
    CockpitCameraConfig, InboundCommand, WorldUiState, dispatch_command, focus_world_canvas,
};
use frontier_core::ghost_lap::compute_ghost_lap_delta;
use leptos::prelude::*;

#[component]
pub fn F1DrivingHUD(ui: WorldUiState) -> impl IntoView {
    view! {
        <Show when=move || ui.telemetry.get().drive.active>
            <aside class="cockpit-hud pointer-events-auto" aria-label="F1 Driving HUD">
                {move || {
                    let t = ui.telemetry.get();
                    let d = &t.drive;
                    let cam = if t.cockpit_mode { "cockpit" } else { "chase" };
                    let progress_rad = d.lap_progress * std::f64::consts::TAU;
                    let ghost = compute_ghost_lap_delta(d.lap_time_s, d.lap_progress, d.speed_mps);
                    let ghost_cls = if ghost.is_ahead {
                        "text-emerald-400 font-bold"
                    } else {
                        "text-amber-400 font-bold"
                    };
                    view! {
                        <>
                            <div
                                class="frontier-drive-progress flex flex-col gap-1"
                                data-testid="drive-state"
                                data-x={format!("{:.4}", d.x)}
                                data-z={format!("{:.4}", d.z)}
                                data-yaw={format!("{:.4}", d.yaw)}
                                data-speed={format!("{:.4}", d.speed_mps)}
                                data-progress={format!("{:.4}", progress_rad)}
                            >
                                <strong>"THE DRIVE"</strong>
                                <span>
                                    {format!(
                                        "{:.2} s · Gate {}/4 · {:.0}%",
                                        d.lap_time_s,
                                        d.sector.min(4),
                                        (d.lap_progress * 100.0).clamp(0.0, 100.0)
                                    )}
                                </span>
                                <div class="flex flex-wrap items-center justify-center gap-x-2 gap-y-1 text-[11px]">
                                    <span class="whitespace-nowrap">"W accel"</span>
                                    <span class="whitespace-nowrap">"S brake/rev"</span>
                                    <span class="whitespace-nowrap">"A/D steer"</span>
                                    <span class="whitespace-nowrap">"Space brake"</span>
                                    <span class="whitespace-nowrap px-1.5 py-0.5 bg-zinc-800 border border-zinc-600 text-amber-300 text-[10px]">"R reset"</span>
                                    <span class="whitespace-nowrap px-1.5 py-0.5 bg-zinc-800 border border-zinc-600 text-cyan-300 text-[10px]">"C camera"</span>
                                </div>
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        dispatch_command(InboundCommand::ResetDrive);
                                        focus_world_canvas();
                                    }
                                >
                                    "Reset vehicle"
                                </button>
                                <small>"Modernised Chrome Era simulator · fictional circuit · no gear/RPM model"</small>
                            </div>

                            <div
                                class="mt-1.5 text-[11px] font-mono"
                                data-testid="cockpit-instruments"
                                data-camera={cam}
                                data-steering={format!("{:.4}", d.steering)}
                                data-speed={format!("{:.4}", d.speed_mps)}
                                data-time={format!("{:.4}", d.lap_time_s)}
                            >
                                <strong>{format!("{} km/h", d.speed_kmh.round() as i64)}</strong>
                                {format!(" · LAP 1 · S{} · {:.2} s · ", d.sector.min(4), d.lap_time_s)}
                                <span class={ghost_cls}>
                                    {format!(
                                        "GHOST: {} {}",
                                        ghost.formatted_delta,
                                        if ghost.is_ahead { "(AHEAD)" } else { "(BEHIND)" }
                                    )}
                                </span>
                                <br />
                                {format!(
                                    "Throttle {}% · Brake {}% · {}",
                                    (d.throttle.abs() * 100.0).round() as i64,
                                    (d.brake * 100.0).round() as i64,
                                    cam
                                )}
                            </div>
                        </>
                    }
                }}

                <div class="mt-2 flex flex-wrap items-center justify-center gap-1">
                    <AudioControls ui=ui />
                    <button
                        type="button"
                        on:click=move |_| {
                            dispatch_command(InboundCommand::ToggleCockpit);
                            focus_world_canvas();
                        }
                    >
                        "Switch camera"
                    </button>
                    <button
                        type="button"
                        on:click=move |_| dispatch_command(InboundCommand::ExitDrive)
                    >
                        "[E] EXIT CAR"
                    </button>
                    <details class="inline-block text-left text-[10px]">
                        <summary>"Camera settings"</summary>
                        <div class="p-2 bg-[#171A20] border border-zinc-600 mt-1 space-y-1">
                            <label class="flex items-center gap-2">
                                "FOV "
                                <input
                                    aria-label="Cockpit FOV"
                                    type="range"
                                    min="55"
                                    max="85"
                                    prop:value=move || format!("{:.0}", ui.cockpit_fov.get())
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f32>() {
                                            let clamped = v.clamp(55.0, 85.0);
                                            ui.cockpit_fov.set(clamped);
                                            dispatch_command(InboundCommand::SetCockpitCamera(
                                                CockpitCameraConfig {
                                                    fov: clamped,
                                                    seat_height: ui.cockpit_seat.get_untracked(),
                                                },
                                            ));
                                        }
                                    }
                                />
                            </label>
                            <label class="flex items-center gap-2">
                                "Seat height "
                                <input
                                    aria-label="Seat height"
                                    type="range"
                                    min="-0.08"
                                    max="0.12"
                                    step="0.01"
                                    prop:value=move || format!("{:.2}", ui.cockpit_seat.get())
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f32>() {
                                            let clamped = v.clamp(-0.08, 0.12);
                                            ui.cockpit_seat.set(clamped);
                                            dispatch_command(InboundCommand::SetCockpitCamera(
                                                CockpitCameraConfig {
                                                    fov: ui.cockpit_fov.get_untracked(),
                                                    seat_height: clamped,
                                                },
                                            ));
                                        }
                                    }
                                />
                            </label>
                        </div>
                    </details>
                </div>
            </aside>
        </Show>
    }
}
