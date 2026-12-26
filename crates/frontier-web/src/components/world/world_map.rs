use crate::components::world::bridge::{InboundCommand, WorldUiState, dispatch_command};
use crate::components::world::modal_frame::WorldModalFrame;
use crate::state::AppState;
use frontier_data::{CIRCUIT_WAYPOINTS, FACILITIES};
use leptos::prelude::*;

fn map_coord(x: f64, z: f64) -> (f64, f64) {
    let svg_x = ((x + 55.0) / 110.0) * 400.0;
    let svg_y = ((z + 55.0) / 110.0) * 400.0;
    (svg_x, svg_y)
}

#[component]
pub fn WorldMap(ui: WorldUiState) -> impl IntoView {
    let app_state = expect_context::<AppState>();
    let selected_id = RwSignal::new(String::from("garage"));

    let circuit_path = StoredValue::new({
        let mut s = String::new();
        for (idx, wp) in CIRCUIT_WAYPOINTS.iter().enumerate() {
            let (x, y) = map_coord(wp[0], wp[2]);
            if idx == 0 {
                s.push_str(&format!("M {x:.1} {y:.1}"));
            } else {
                s.push_str(&format!(" L {x:.1} {y:.1}"));
            }
        }
        s.push_str(" Z");
        s
    });

    let (sf_x, sf_y) = map_coord(-24.0, -2.0);
    let active_fac = Signal::derive(move || {
        let sel = selected_id.get();
        FACILITIES
            .iter()
            .find(|f| f.id == sel)
            .unwrap_or(&FACILITIES[0])
    });

    let fly_to = move |fac_id: String| {
        dispatch_command(InboundCommand::StopDroneTour);
        ui.active_facility_id.set(Some(fac_id.clone()));
        dispatch_command(InboundCommand::FlyToFacility(fac_id));
        app_state.minimap_open.set(false);
    };

    let return_to_spawn = move |_| {
        dispatch_command(InboundCommand::ReturnToSpawn);
        ui.active_facility_id.set(None);
        app_state.minimap_open.set(false);
    };

    view! {
        <Show when=move || app_state.minimap_open.get()>
            <WorldModalFrame
                aria_label="Cartographer campus map"
                overlay_class="fixed inset-0 z-[90] flex items-center justify-center bg-black/80 backdrop-blur-md p-4 font-silkscreen select-none"
                panel_class="w-full max-w-4xl max-h-[92vh] overflow-y-auto mc-panel-dark border-4 border-[#52525b] shadow-2xl p-5 md:p-7 relative"
            >
                    <div class="flex flex-wrap items-center justify-between gap-2 border-b-2 border-zinc-700 pb-3 mb-4">
                        <div class="flex items-center gap-3">
                            <button
                                type="button"
                                class="mc-btn px-3 py-1.5 text-xs text-white"
                                on:click=return_to_spawn
                            >
                                "Return to spawn"
                            </button>
                            <span class="font-pixel text-[9px] text-amber-400 uppercase tracking-widest">
                                "CARTOGRAPHER MAP // MOTORSPORT CAMPUS"
                            </span>
                        </div>
                        <button
                            type="button"
                            on:click=move |_| app_state.minimap_open.set(false)
                            class="mc-btn px-2.5 py-1.5 text-xs text-zinc-200 hover:text-white"
                            aria-label="Close map"
                        >
                            "X"
                        </button>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-3 gap-5 items-start">
                        <div class="md:col-span-2 relative aspect-square w-full bg-[#1b2617] border-4 border-zinc-700 overflow-hidden">
                            <svg viewBox="0 0 400 400" class="w-full h-full p-2" role="img" aria-label="Interactive Campus Map">
                                <circle cx="200" cy="200" r="185" fill="#2d4a1d" stroke="#4d7c0f" stroke-width="4" />
                                <circle cx="200" cy="200" r="180" fill="#365e23" />
                                <circle cx="230" cy="190" r="25" fill="#2563eb" stroke="#1d4ed8" stroke-width="2" />
                                <path d={circuit_path.get_value()} fill="none" stroke="#ef4444" stroke-width="14" stroke-linecap="round" stroke-linejoin="round" />
                                <path d={circuit_path.get_value()} fill="none" stroke="#18181b" stroke-width="10" stroke-linecap="round" stroke-linejoin="round" />
                                <path d={circuit_path.get_value()} fill="none" stroke="#ffffff" stroke-width="1.5" stroke-dasharray="4 4" />
                                <rect x={sf_x - 4.0} y={sf_y - 2.0} width="8" height="4" fill="#fbbf24" />
                                {FACILITIES
                                    .iter()
                                    .map(|fac| {
                                        let (sx, sy) = map_coord(fac.coordinates[0], fac.coordinates[2]);
                                        let id_cmp = fac.id.clone();
                                        let id_sel = fac.id.clone();
                                        let short = fac
                                            .code
                                            .split(" / ")
                                            .nth(1)
                                            .unwrap_or(&fac.code)
                                            .to_string();
                                        view! {
                                            <g class="cursor-pointer" on:click=move |_| selected_id.set(id_sel.clone())>
                                                <rect
                                                    x={sx - 8.0}
                                                    y={sy - 8.0}
                                                    width="16"
                                                    height="16"
                                                    fill={fac.color_accent.clone()}
                                                    stroke="#ffffff"
                                                    stroke-width=move || if selected_id.get() == id_cmp { "3" } else { "1.5" }
                                                />
                                                <text x={sx + 12.0} y={sy + 4.0} fill="#ffffff" font-size="9" font-family="monospace" font-weight="bold">
                                                    {short}
                                                </text>
                                            </g>
                                        }
                                    })
                                    .collect_view()}
                                {move || {
                                    let t = ui.telemetry.get();
                                    let (px, py) = map_coord(t.x, t.z);
                                    view! {
                                        <g transform={format!("translate({px:.1}, {py:.1})")}>
                                            <circle cx="0" cy="0" r="5" fill="#38bdf8" />
                                            <circle cx="0" cy="0" r="10" fill="none" stroke="#38bdf8" stroke-width="2" />
                                        </g>
                                    }
                                }}
                            </svg>
                        </div>

                        <div class="mc-panel-dark border-2 border-zinc-700 p-4 flex flex-col justify-between gap-4">
                            {move || {
                                let fac = active_fac.get();
                                let fac_id = fac.id.clone();
                                let slug = fac.project_slug.clone();
                                view! {
                                    <div class="space-y-3">
                                        <div class="font-pixel text-[8px] text-amber-400">{fac.code.clone()}</div>
                                        <h3 class="text-sm font-bold text-white">{fac.name.clone()}</h3>
                                        <div class="text-[10px] text-sky-300 font-mono">{fac.tagline.clone()}</div>
                                        <p class="text-[11px] text-zinc-300 font-sans leading-relaxed">{fac.description.clone()}</p>
                                        <div class="space-y-1">
                                            {fac.features
                                                .iter()
                                                .take(3)
                                                .map(|feat| {
                                                    view! {
                                                        <div class="text-[10px] text-zinc-300 font-mono">
                                                            {format!("> {feat}")}
                                                        </div>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                        <div class="space-y-2 pt-2 border-t border-zinc-700">
                                            <button
                                                type="button"
                                                on:click=move |_| fly_to(fac_id.clone())
                                                class="mc-btn w-full py-2 px-3 text-xs text-white"
                                            >
                                                "TRAVEL TO FACILITY"
                                            </button>
                                            {slug.map(|s| {
                                                view! {
                                                    <a
                                                        href={format!("/work/{s}")}
                                                        class="mc-btn block text-center w-full py-2 px-3 text-xs text-zinc-200 hover:text-white"
                                                    >
                                                        "OPEN CASE STUDY"
                                                    </a>
                                                }
                                            })}
                                        </div>
                                    </div>
                                }
                            }}
                        </div>
                    </div>

                    <div class="mt-4 pt-3 border-t-2 border-zinc-700 flex flex-wrap gap-1.5">
                        {FACILITIES
                            .iter()
                            .map(|fac| {
                                let id_go = fac.id.clone();
                                let label = fac
                                    .code
                                    .split(" / ")
                                    .nth(1)
                                    .unwrap_or(&fac.id)
                                    .to_string();
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| fly_to(id_go.clone())
                                        class="mc-btn px-2 py-1 text-[10px] font-mono text-zinc-200 hover:text-white"
                                    >
                                        {label}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
            </WorldModalFrame>
        </Show>
    }
}
