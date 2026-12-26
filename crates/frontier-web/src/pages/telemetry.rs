use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelLampTone, VoxelPanel, VoxelPanelMaterial,
};
use frontier_core::fast_f1::{
    MONZA_2024_PROFILE, SILVERSTONE_2024_PROFILE, compute_telemetry_correlation,
};
use frontier_core::ghost_lap::{
    compute_ghost_lap_delta, get_ghost_lap_reference, sample_ghost_car_at_progress,
};
use leptos::prelude::*;

#[component]
pub fn TelemetryPage() -> impl IntoView {
    let profile_id = RwSignal::new(String::from("monza-2024"));
    let progress_pct = RwSignal::new(42_u32);
    let pace_offset_s = RwSignal::new(0.45_f64);

    let active_profile = Memo::new(move |_| {
        if profile_id.get() == "silverstone-2024" {
            SILVERSTONE_2024_PROFILE.clone()
        } else {
            MONZA_2024_PROFILE.clone()
        }
    });

    let correlation = Memo::new(move |_| {
        let reference = get_ghost_lap_reference();
        compute_telemetry_correlation(&reference.samples, &active_profile.get())
    });

    let ghost_delta = Memo::new(move |_| {
        let p = f64::from(progress_pct.get()) / 100.0;
        let ghost = sample_ghost_car_at_progress(p);
        compute_ghost_lap_delta(ghost.time + pace_offset_s.get(), p, ghost.speed * 0.98)
    });

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="TELEMETRY: LINKED"
                location="FASTF1 & GHOST COMPARATOR"
                badge_text="R2 CORRELATION"
                badge_label="60 HZ TRACE"
                badge_href="/chaos"
            />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap items-center gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Cyan>"MOTORSPORT // FASTF1 CORRELATION"</VoxelBadge>
                        <VoxelBadge tone=VoxelBadgeTone::Emerald>"REFERENCE PROFILE OVERLAY"</VoxelBadge>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">
                        "FASTF1 TELEMETRY OVERLAY"
                    </h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300 max-w-3xl bg-black/40 p-3 border-l-2 border-cyan-400">
                        "Compare reference Grand Prix speed traces (Monza 2024 & Silverstone 2024) against the deterministic 60 Hz vehicle model and inspect Ghost Lap delta scrubbing."
                    </p>
                </header>

                <div class="flex flex-wrap gap-3">
                    <button
                        type="button"
                        on:click=move |_| { let _ = profile_id.try_set("monza-2024".to_string()); }
                        class=move || if profile_id.get() == "monza-2024" {
                            "voxel-btn voxel-btn-gold px-4 py-2 text-[10px] font-pixel"
                        } else {
                            "voxel-btn px-4 py-2 text-[10px] font-pixel"
                        }
                    >
                        "MONZA 2024 (1:21.432)"
                    </button>
                    <button
                        type="button"
                        on:click=move |_| { let _ = profile_id.try_set("silverstone-2024".to_string()); }
                        class=move || if profile_id.get() == "silverstone-2024" {
                            "voxel-btn voxel-btn-cyan px-4 py-2 text-[10px] font-pixel"
                        } else {
                            "voxel-btn px-4 py-2 text-[10px] font-pixel"
                        }
                    >
                        "SILVERSTONE 2024 (1:27.810)"
                    </button>
                </div>

                <VoxelPanel
                    material=VoxelPanelMaterial::Carbon
                    title="SPEED TRACE CORRELATION"
                    title_lamp=VoxelLampTone::Cyan
                >
                    {move || {
                        let corr = correlation.get();
                        let prof = active_profile.get();
                        let f1_pts: String = corr
                            .spatial_data_points
                            .iter()
                            .map(|pt| {
                                let x = 36.0 + (pt.progress_pct as f64 / 100.0) * 540.0;
                                let y = 190.0 - ((pt.f1_speed_kmh as f64 - 50.0) / 320.0) * 165.0;
                                format!("{x:.1},{y:.1}")
                            })
                            .collect::<Vec<_>>()
                            .join(" ");
                        let sim_pts: String = corr
                            .spatial_data_points
                            .iter()
                            .map(|pt| {
                                let x = 36.0 + (pt.progress_pct as f64 / 100.0) * 540.0;
                                let y = 190.0 - ((pt.sim_speed_kmh as f64 - 50.0) / 320.0) * 165.0;
                                format!("{x:.1},{y:.1}")
                            })
                            .collect::<Vec<_>>()
                            .join(" ");
                        let scrub_x = 36.0 + (f64::from(progress_pct.get()) / 100.0) * 540.0;
                        let delta = ghost_delta.get();
                        view! {
                            <div class="space-y-5">
                                <div class="grid grid-cols-2 sm:grid-cols-4 gap-3 font-mono">
                                    <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                        <div class="text-[9px] text-zinc-400 uppercase">"R-SQUARED"</div>
                                        <div class="font-pixel text-sm text-emerald-300 mt-1">{format!("{:.3}", corr.r_squared)}</div>
                                        <div class="text-[10px] text-zinc-400">{format!("r = {:.3}", corr.pearson_r)}</div>
                                    </div>
                                    <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                        <div class="text-[9px] text-zinc-400 uppercase">"MEAN SPEED"</div>
                                        <div class="font-pixel text-sm text-cyan-300 mt-1">{format!("{} km/h", corr.sim_mean_speed_kmh)}</div>
                                        <div class="text-[10px] text-zinc-400">{format!("Ref: {} km/h", corr.f1_mean_speed_kmh)}</div>
                                    </div>
                                    <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                        <div class="text-[9px] text-zinc-400 uppercase">"MAX DELTA"</div>
                                        <div class="font-pixel text-sm text-amber-300 mt-1">{format!("{} km/h", corr.max_speed_delta_kmh)}</div>
                                        <div class="text-[10px] text-zinc-400">{format!("Apex: {:.1}%", corr.apex_correlation_pct)}</div>
                                    </div>
                                    <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                        <div class="text-[9px] text-zinc-400 uppercase">"GHOST DELTA"</div>
                                        <div class=if delta.is_ahead { "font-pixel text-sm text-emerald-300 mt-1" } else { "font-pixel text-sm text-red-300 mt-1" }>
                                            {delta.formatted_delta.clone()}
                                        </div>
                                        <div class="text-[10px] text-zinc-400">{format!("{} vs {} km/h", delta.player_speed_kmh, delta.ghost_speed_kmh)}</div>
                                    </div>
                                </div>

                                <div class="space-y-2">
                                    <h2 class="font-pixel text-[11px] text-white uppercase">
                                        {format!("{} — {} ({})", prof.circuit_name, prof.driver, prof.reference_lap_time)}
                                    </h2>
                                    <div class="bg-[#0e1015] border border-[#2d333d] p-2">
                                        <svg viewBox="0 0 600 220" class="w-full h-auto max-w-full block" role="img" aria-label="FastF1 vs simulation speed trace overlay">
                                            <line x1="36" y1="25" x2="576" y2="25" stroke="#1f2530" stroke-dasharray="4 4" />
                                            <line x1="36" y1="108" x2="576" y2="108" stroke="#1f2530" stroke-dasharray="4 4" />
                                            <line x1="36" y1="190" x2="576" y2="190" stroke="#3f4756" />
                                            <line x1={format!("{scrub_x:.1}")} y1="20" x2={format!("{scrub_x:.1}")} y2="190" stroke="#f59e0b" stroke-width="1.5" stroke-dasharray="3 3" />
                                            <polyline points=f1_pts fill="none" stroke="#ef4444" stroke-width="2" />
                                            <polyline points=sim_pts fill="none" stroke="#22d3ee" stroke-width="2" stroke-dasharray="5 3" />
                                            <text x="6" y="30" fill="#94a3b8" font-size="9" font-family="monospace">"370"</text>
                                            <text x="6" y="112" fill="#94a3b8" font-size="9" font-family="monospace">"210"</text>
                                            <text x="12" y="193" fill="#94a3b8" font-size="9" font-family="monospace">"50"</text>
                                            <text x="410" y="18" fill="#ef4444" font-size="9" font-family="monospace">"-- F1 Ref"</text>
                                            <text x="485" y="18" fill="#22d3ee" font-size="9" font-family="monospace">"-- 60Hz Sim"</text>
                                        </svg>
                                    </div>
                                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-4 font-mono text-xs pt-1">
                                        <label class="block space-y-1">
                                            <span class="flex justify-between text-zinc-300">
                                                <span>"Lap Progress Scrubber"</span>
                                                <span class="text-amber-300">{move || format!("{}%", progress_pct.get())}</span>
                                            </span>
                                            <input
                                                type="range" min="0" max="100" step="1"
                                                class="w-full accent-amber-400"
                                                prop:value=move || progress_pct.get().to_string()
                                                on:input=move |ev| {
                                                    if let Ok(v) = event_target_value(&ev).parse::<u32>() {
                                                        let _ = progress_pct.try_set(v);
                                                    }
                                                }
                                            />
                                        </label>
                                        <label class="block space-y-1">
                                            <span class="flex justify-between text-zinc-300">
                                                <span>"Ghost Pace Offset"</span>
                                                <span class="text-cyan-300">{move || format!("{:+.2} s", pace_offset_s.get())}</span>
                                            </span>
                                            <input
                                                type="range" min="-2.0" max="2.0" step="0.05"
                                                class="w-full accent-cyan-400"
                                                prop:value=move || pace_offset_s.get().to_string()
                                                on:input=move |ev| {
                                                    if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                                        let _ = pace_offset_s.try_set(v);
                                                    }
                                                }
                                            />
                                        </label>
                                    </div>
                                </div>

                                <div class="space-y-2">
                                    <h3 class="font-pixel text-[10px] text-amber-300 uppercase">"Key Corners"</h3>
                                    <div class="overflow-x-auto max-w-full">
                                        <table class="w-full min-w-[500px] text-left font-mono text-xs border-collapse">
                                            <thead>
                                                <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px] uppercase">
                                                    <th class="py-2 pr-3">"Corner"</th>
                                                    <th class="py-2 pr-3">"Dist %"</th>
                                                    <th class="py-2 pr-3">"Apex km/h"</th>
                                                    <th class="py-2 pr-3">"Gear"</th>
                                                    <th class="py-2">"Notes"</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                {prof.key_corners.into_iter().map(|k| view! {
                                                    <tr class="border-b border-[#222730]">
                                                        <td class="py-2 pr-3 text-zinc-100">{k.name}</td>
                                                        <td class="py-2 pr-3 text-amber-300">{format!("{:.0}%", k.distance_pct * 100.0)}</td>
                                                        <td class="py-2 pr-3 text-cyan-300">{format!("{:.0}", k.apex_speed_kmh)}</td>
                                                        <td class="py-2 pr-3 text-white">{k.gear}</td>
                                                        <td class="py-2 text-zinc-400">{k.description}</td>
                                                    </tr>
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                </div>
                            </div>
                        }
                    }}
                </VoxelPanel>
            </main>
            <PortfolioFooter />
        </div>
    }
}
