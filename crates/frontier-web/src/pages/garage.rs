use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelLampTone, VoxelPanel, VoxelPanelMaterial,
};
use frontier_core::garage::{
    AntiRollBarStiffness, DEFAULT_SETUP_PARAMETERS, DrsProfile, ErsDeploymentMode, GARAGE_CIRCUITS,
    HandlingCharacteristic, LimitingFactor, PorpoisingRisk, SETUP_PRESETS, VehicleSetupParameters,
    simulate_vehicle_setup,
};
use leptos::prelude::*;

fn parse_drs(s: &str) -> DrsProfile {
    match s {
        "monza_low_drag" => DrsProfile::MonzaLowDrag,
        "monaco_high_downforce" => DrsProfile::MonacoHighDownforce,
        _ => DrsProfile::Balanced,
    }
}

fn drs_str(d: DrsProfile) -> &'static str {
    match d {
        DrsProfile::MonzaLowDrag => "monza_low_drag",
        DrsProfile::Balanced => "balanced",
        DrsProfile::MonacoHighDownforce => "monaco_high_downforce",
    }
}

fn parse_arb(s: &str) -> AntiRollBarStiffness {
    match s {
        "soft" => AntiRollBarStiffness::Soft,
        "stiff" => AntiRollBarStiffness::Stiff,
        _ => AntiRollBarStiffness::Medium,
    }
}

fn arb_str(a: AntiRollBarStiffness) -> &'static str {
    match a {
        AntiRollBarStiffness::Soft => "soft",
        AntiRollBarStiffness::Medium => "medium",
        AntiRollBarStiffness::Stiff => "stiff",
    }
}

fn parse_ers(s: &str) -> ErsDeploymentMode {
    match s {
        "balanced_race" => ErsDeploymentMode::BalancedRace,
        "overtake_boost" => ErsDeploymentMode::OvertakeBoost,
        _ => ErsDeploymentMode::QualifyingHotlap,
    }
}

fn ers_str(e: ErsDeploymentMode) -> &'static str {
    match e {
        ErsDeploymentMode::QualifyingHotlap => "qualifying_hotlap",
        ErsDeploymentMode::BalancedRace => "balanced_race",
        ErsDeploymentMode::OvertakeBoost => "overtake_boost",
    }
}

#[component]
pub fn GaragePage() -> impl IntoView {
    let circuit_id = RwSignal::new(String::from("monza"));
    let setup = RwSignal::new(DEFAULT_SETUP_PARAMETERS);

    let active_circuit = Memo::new(move |_| {
        let id = circuit_id.get();
        GARAGE_CIRCUITS
            .iter()
            .find(|c| c.id == id)
            .cloned()
            .unwrap_or_else(|| GARAGE_CIRCUITS[0].clone())
    });

    let sim_result =
        Memo::new(move |_| simulate_vehicle_setup(&setup.get(), &active_circuit.get()));

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="GARAGE: ONLINE"
                location="VEHICLE DYNAMICS BENCH"
                badge_text="BROWSER SIM"
                badge_label="AERO / GRIP MODEL"
                badge_href="/strategy"
            />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap items-center gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Red>"MOTORSPORT // VEHICLE DYNAMICS"</VoxelBadge>
                        <VoxelBadge tone=VoxelBadgeTone::Cyan>"DETERMINISTIC BROWSER SOLVER"</VoxelBadge>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">
                        "F1 GARAGE & SETUP BENCH"
                    </h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300 max-w-3xl leading-relaxed bg-black/40 p-3 border-l-2 border-red-500">
                        "Tune wing angles, ground-effect ride height, suspension stiffness, and ERS deployment across Monza, Silverstone, Monaco, and Spa. All lap times come from the pure Rust quasi-steady aero/grip model."
                    </p>
                </header>

                <section class="space-y-3">
                    <h2 class="font-pixel text-xs sm:text-sm text-amber-300 uppercase">"1. Select Circuit & Preset"</h2>
                    <div class="grid grid-cols-2 lg:grid-cols-4 gap-3">
                        {GARAGE_CIRCUITS
                            .iter()
                            .map(|c| {
                                let id = c.id.clone();
                                let id_cmp = c.id.clone();
                                let name = c.name.clone();
                                let loc = c.location.clone();
                                let rec = c.track_record_time_sec;
                                view! {
                                    <button
                                        type="button"
                                        data-testid=format!("garage-circuit-{}", c.id)
                                        on:click=move |_| { let _ = circuit_id.try_set(id.clone()); }
                                        class=move || {
                                            if circuit_id.get() == id_cmp {
                                                "text-left p-3 border-2 border-amber-400 bg-[#251f10] transition-colors min-w-0"
                                            } else {
                                                "text-left p-3 border-2 border-[#3f4756] bg-[#16181e] hover:border-zinc-400 transition-colors min-w-0"
                                            }
                                        }
                                    >
                                        <div class="font-pixel text-[10px] text-white uppercase truncate">{name}</div>
                                        <div class="font-mono text-[10px] text-zinc-400 mt-1 truncate">{loc}</div>
                                        <div class="font-mono text-[10px] text-cyan-300 mt-1">{format!("Ref: {rec:.3}s")}</div>
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <div class="flex flex-wrap gap-2">
                        {SETUP_PRESETS
                            .iter()
                            .map(|p| {
                                let preset_setup = p.setup.clone();
                                let preset_circuit = p.circuit_id.clone();
                                let label = p.name.clone();
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| {
                                            let _ = circuit_id.try_set(preset_circuit.clone());
                                            let _ = setup.try_set(preset_setup.clone());
                                        }
                                        class="voxel-btn px-3 py-1.5 text-[10px] font-pixel text-cyan-300 hover:text-white"
                                    >
                                        {label}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 min-w-0">
                    <VoxelPanel
                        material=VoxelPanelMaterial::Deepslate
                        title="SETUP CONTROLS"
                        title_lamp=VoxelLampTone::Amber
                        class="lg:col-span-5 min-w-0"
                    >
                        <div class="space-y-4 font-mono text-xs">
                            <h2 class="font-pixel text-[11px] text-white uppercase">"Aerodynamics & Platform"</h2>
                            <label class="block space-y-1">
                                <span class="flex justify-between text-zinc-300">
                                    <span>"Front Wing Angle"</span>
                                    <span class="text-cyan-300">{move || format!("{:.0} deg", setup.get().front_wing_angle_deg)}</span>
                                </span>
                                <input
                                    type="range" min="10" max="50" step="1"
                                    class="w-full accent-amber-400"
                                    prop:value=move || setup.get().front_wing_angle_deg.to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            let _ = setup.try_update(|s| s.front_wing_angle_deg = v);
                                        }
                                    }
                                />
                            </label>
                            <label class="block space-y-1">
                                <span class="flex justify-between text-zinc-300">
                                    <span>"Rear Wing Angle"</span>
                                    <span class="text-cyan-300">{move || format!("{:.0} deg", setup.get().rear_wing_angle_deg)}</span>
                                </span>
                                <input
                                    type="range" min="12" max="58" step="1"
                                    class="w-full accent-amber-400"
                                    prop:value=move || setup.get().rear_wing_angle_deg.to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            let _ = setup.try_update(|s| s.rear_wing_angle_deg = v);
                                        }
                                    }
                                />
                            </label>
                            <label class="block space-y-1">
                                <span class="flex justify-between text-zinc-300">
                                    <span>"Front Ride Height"</span>
                                    <span class="text-cyan-300">{move || format!("{:.0} mm", setup.get().front_ride_height_mm)}</span>
                                </span>
                                <input
                                    type="range" min="16" max="50" step="1"
                                    class="w-full accent-cyan-400"
                                    prop:value=move || setup.get().front_ride_height_mm.to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            let _ = setup.try_update(|s| s.front_ride_height_mm = v);
                                        }
                                    }
                                />
                            </label>
                            <label class="block space-y-1">
                                <span class="flex justify-between text-zinc-300">
                                    <span>"Front Spring Rate"</span>
                                    <span class="text-cyan-300">{move || format!("{:.0} N/mm", setup.get().front_spring_rate_nmm)}</span>
                                </span>
                                <input
                                    type="range" min="100" max="240" step="5"
                                    class="w-full accent-cyan-400"
                                    prop:value=move || setup.get().front_spring_rate_nmm.to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            let _ = setup.try_update(|s| s.front_spring_rate_nmm = v);
                                        }
                                    }
                                />
                            </label>
                            <label class="block space-y-1">
                                <span class="flex justify-between text-zinc-300">
                                    <span>"Brake Bias (Front)"</span>
                                    <span class="text-cyan-300">{move || format!("{:.1}%", setup.get().brake_bias_pct)}</span>
                                </span>
                                <input
                                    type="range" min="50" max="62" step="0.5"
                                    class="w-full accent-red-400"
                                    prop:value=move || setup.get().brake_bias_pct.to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            let _ = setup.try_update(|s| s.brake_bias_pct = v);
                                        }
                                    }
                                />
                            </label>
                            <label class="block space-y-1">
                                <span class="flex justify-between text-zinc-300">
                                    <span>"On-Throttle Diff"</span>
                                    <span class="text-cyan-300">{move || format!("{:.0}%", setup.get().differential_on_throttle_pct)}</span>
                                </span>
                                <input
                                    type="range" min="50" max="95" step="1"
                                    class="w-full accent-emerald-400"
                                    prop:value=move || setup.get().differential_on_throttle_pct.to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            let _ = setup.try_update(|s| s.differential_on_throttle_pct = v);
                                        }
                                    }
                                />
                            </label>

                            <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-1">
                                <label class="space-y-1">
                                    <span class="text-zinc-400 block">"DRS Profile"</span>
                                    <select
                                        class="w-full bg-[#101216] border border-[#3f4756] p-1.5 text-zinc-100"
                                        prop:value=move || drs_str(setup.get().drs_profile)
                                        on:change=move |ev| {
                                            let val = event_target_value(&ev);
                                            let _ = setup.try_update(|s| s.drs_profile = parse_drs(&val));
                                        }
                                    >
                                        <option value="monza_low_drag">"Monza Low Drag"</option>
                                        <option value="balanced">"Balanced"</option>
                                        <option value="monaco_high_downforce">"Monaco High Downforce"</option>
                                    </select>
                                </label>
                                <label class="space-y-1">
                                    <span class="text-zinc-400 block">"ERS Mode"</span>
                                    <select
                                        class="w-full bg-[#101216] border border-[#3f4756] p-1.5 text-zinc-100"
                                        prop:value=move || ers_str(setup.get().ers_deployment_mode)
                                        on:change=move |ev| {
                                            let val = event_target_value(&ev);
                                            let _ = setup.try_update(|s| s.ers_deployment_mode = parse_ers(&val));
                                        }
                                    >
                                        <option value="qualifying_hotlap">"Qualifying Hotlap"</option>
                                        <option value="balanced_race">"Balanced Race"</option>
                                        <option value="overtake_boost">"Overtake Boost"</option>
                                    </select>
                                </label>
                                <label class="space-y-1">
                                    <span class="text-zinc-400 block">"Front ARB"</span>
                                    <select
                                        class="w-full bg-[#101216] border border-[#3f4756] p-1.5 text-zinc-100"
                                        prop:value=move || arb_str(setup.get().anti_roll_bar_front)
                                        on:change=move |ev| {
                                            let val = event_target_value(&ev);
                                            let _ = setup.try_update(|s| s.anti_roll_bar_front = parse_arb(&val));
                                        }
                                    >
                                        <option value="soft">"Soft"</option>
                                        <option value="medium">"Medium"</option>
                                        <option value="stiff">"Stiff"</option>
                                    </select>
                                </label>
                                <label class="flex items-center gap-2 pt-4 cursor-pointer">
                                    <input
                                        type="checkbox"
                                        class="accent-amber-400"
                                        prop:checked=move || setup.get().gurney_flap_enabled
                                        on:change=move |ev| {
                                            let checked = event_target_checked(&ev);
                                            let _ = setup.try_update(|s: &mut VehicleSetupParameters| s.gurney_flap_enabled = checked);
                                        }
                                    />
                                    <span class="text-zinc-200">"Gurney Flap"</span>
                                </label>
                            </div>
                        </div>
                    </VoxelPanel>

                    <div class="lg:col-span-7 space-y-5 min-w-0">
                        <VoxelPanel
                            material=VoxelPanelMaterial::Carbon
                            title="SIMULATION OUTPUT"
                            title_lamp=VoxelLampTone::Emerald
                        >
                            {move || {
                                let res = sim_result.get();
                                let c = active_circuit.get();
                                let porp_text = match res.porpoising_risk {
                                    PorpoisingRisk::None => ("NONE", "text-emerald-300"),
                                    PorpoisingRisk::Moderate => ("MODERATE", "text-amber-300"),
                                    PorpoisingRisk::Severe => ("SEVERE", "text-red-300"),
                                };
                                let handling_text = match res.handling_characteristic {
                                    HandlingCharacteristic::Understeer => "UNDERSTEER",
                                    HandlingCharacteristic::Neutral => "NEUTRAL",
                                    HandlingCharacteristic::Oversteer => "OVERSTEER",
                                };
                                let pts: String = res
                                    .telemetry_speed_curve
                                    .iter()
                                    .map(|pt| {
                                        let x = 36.0 + pt.distance_pct * 540.0;
                                        let y = 185.0 - ((pt.speed_kmh as f64 - 50.0) / 330.0) * 160.0;
                                        format!("{x:.1},{y:.1}")
                                    })
                                    .collect::<Vec<_>>()
                                    .join(" ");
                                view! {
                                    <div class="space-y-4">
                                        <div class="grid grid-cols-2 sm:grid-cols-4 gap-3 font-mono">
                                            <div class="p-2.5 bg-[#121418] border border-[#2d333d]" data-testid="garage-lap-time">
                                                <div class="text-[9px] text-zinc-400 uppercase">"LAP TIME"</div>
                                                <div class="font-pixel text-sm text-amber-300 mt-1">{res.simulated_lap_time_formatted.clone()}</div>
                                                <div class="text-[10px] text-zinc-400">{format!("{:+.3}s vs ref", res.delta_to_record_sec)}</div>
                                            </div>
                                            <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                                <div class="text-[9px] text-zinc-400 uppercase">"TOP SPEED"</div>
                                                <div class="font-pixel text-sm text-cyan-300 mt-1">{format!("{} km/h", res.top_speed_kmh)}</div>
                                                <div class="text-[10px] text-zinc-400">{format!("Cd {:.3}", res.drag_coefficient_cd)}</div>
                                            </div>
                                            <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                                <div class="text-[9px] text-zinc-400 uppercase">"AERO L/D"</div>
                                                <div class="font-pixel text-sm text-emerald-300 mt-1">{format!("{:.2}", res.aero_efficiency_ld)}</div>
                                                <div class="text-[10px] text-zinc-400">{format!("Bal {:.1}%", res.aero_balance_pct)}</div>
                                            </div>
                                            <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                                <div class="text-[9px] text-zinc-400 uppercase">"PLATFORM"</div>
                                                <div class=format!("font-pixel text-xs mt-1 {}", porp_text.1)>{porp_text.0}</div>
                                                <div class="text-[10px] text-zinc-400">{handling_text}</div>
                                            </div>
                                        </div>

                                        <div class="space-y-1.5">
                                            <h2 class="font-pixel text-[10px] text-zinc-200 uppercase">
                                                {format!("Speed Profile SVG — {}", c.name)}
                                            </h2>
                                            <div class="bg-[#0e1015] border border-[#2d333d] p-2">
                                                <svg viewBox="0 0 600 210" class="w-full h-auto max-w-full block" role="img" aria-label="Simulated lap speed trace">
                                                    <line x1="36" y1="25" x2="576" y2="25" stroke="#1f2530" stroke-dasharray="4 4" />
                                                    <line x1="36" y1="105" x2="576" y2="105" stroke="#1f2530" stroke-dasharray="4 4" />
                                                    <line x1="36" y1="185" x2="576" y2="185" stroke="#3f4756" />
                                                    <line x1="36" y1="25" x2="36" y2="185" stroke="#3f4756" />
                                                    <text x="6" y="30" fill="#94a3b8" font-size="9" font-family="monospace">"360"</text>
                                                    <text x="6" y="109" fill="#94a3b8" font-size="9" font-family="monospace">"200"</text>
                                                    <text x="12" y="188" fill="#94a3b8" font-size="9" font-family="monospace">"50"</text>
                                                    <polyline
                                                        points=pts
                                                        fill="none"
                                                        stroke="#22d3ee"
                                                        stroke-width="2.5"
                                                    />
                                                </svg>
                                            </div>
                                        </div>

                                        <div class="grid grid-cols-3 gap-2 font-mono text-[11px]">
                                            <div class="bg-[#121418] border border-[#2d333d] p-2">
                                                <span class="text-zinc-400 block">"Downforce @250"</span>
                                                <span class="text-white">{format!("{} N", res.total_downforce_at_250_n)}</span>
                                            </div>
                                            <div class="bg-[#121418] border border-[#2d333d] p-2">
                                                <span class="text-zinc-400 block">"Drag @250"</span>
                                                <span class="text-white">{format!("{} N", res.total_drag_at_250_n)}</span>
                                            </div>
                                            <div class="bg-[#121418] border border-[#2d333d] p-2">
                                                <span class="text-zinc-400 block">"Peak Lateral / Brake"</span>
                                                <span class="text-white">{format!("{:.2}G / {:.2}G", res.peak_lateral_g, res.peak_braking_g)}</span>
                                            </div>
                                        </div>

                                        <div class="space-y-2">
                                            <h3 class="font-pixel text-[10px] text-amber-300 uppercase">"Key Corner Speeds"</h3>
                                            <div class="overflow-x-auto max-w-full">
                                                <table class="w-full min-w-[440px] text-left font-mono text-xs border-collapse">
                                                    <thead>
                                                        <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px] uppercase">
                                                            <th class="py-2 pr-3">"Corner"</th>
                                                            <th class="py-2 pr-3">"Apex km/h"</th>
                                                            <th class="py-2 pr-3">"Lateral G"</th>
                                                            <th class="py-2">"Limiting"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {res.key_corner_speeds.into_iter().map(|k| {
                                                            let lim = match k.limiting_factor {
                                                                LimitingFactor::Aero => "AERO",
                                                                LimitingFactor::Mechanical => "MECHANICAL",
                                                                LimitingFactor::Power => "POWER",
                                                            };
                                                            view! {
                                                                <tr class="border-b border-[#222730]">
                                                                    <td class="py-2 pr-3 text-zinc-200">{k.corner_name}</td>
                                                                    <td class="py-2 pr-3 text-cyan-300">{k.apex_speed_kmh}</td>
                                                                    <td class="py-2 pr-3 text-emerald-300">{format!("{:.2}G", k.lateral_g)}</td>
                                                                    <td class="py-2 text-amber-300">{lim}</td>
                                                                </tr>
                                                            }
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            </div>
                                        </div>
                                    </div>
                                }
                            }}
                        </VoxelPanel>
                    </div>
                </div>
            </main>
            <PortfolioFooter />
        </div>
    }
}
