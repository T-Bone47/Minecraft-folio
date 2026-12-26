use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelLampTone, VoxelPanel, VoxelPanelMaterial,
};
use frontier_core::strategy::{
    CANONICAL_STRATEGY_PLANS, MONZA_DEFAULT_ENVIRONMENT, TireCompound,
    try_run_monte_carlo_race_simulation,
};
use leptos::prelude::*;

fn compound_color(c: TireCompound) -> &'static str {
    match c {
        TireCompound::Soft => "#ef4444",
        TireCompound::Medium => "#f59e0b",
        TireCompound::Hard => "#e5e7eb",
        TireCompound::Intermediate => "#10b981",
        TireCompound::Wet => "#3b82f6",
    }
}

#[component]
pub fn StrategyPage() -> impl IntoView {
    let selected_id = RwSignal::new(CANONICAL_STRATEGY_PLANS[0].id.clone());
    let track_temp = RwSignal::new(MONZA_DEFAULT_ENVIRONMENT.track_temp_celsius);
    let pit_loss = RwSignal::new(MONZA_DEFAULT_ENVIRONMENT.pit_lane_loss_sec);
    let sc_prob = RwSignal::new(MONZA_DEFAULT_ENVIRONMENT.safety_car_probability_per_lap);
    let iterations = RwSignal::new(250_usize);
    let run_count = RwSignal::new(1_u32);

    let env_memo = Memo::new(move |_| {
        let mut env = MONZA_DEFAULT_ENVIRONMENT.clone();
        env.track_temp_celsius = track_temp.get();
        env.pit_lane_loss_sec = pit_loss.get();
        env.safety_car_probability_per_lap = sc_prob.get();
        env
    });

    let all_summaries = Memo::new(move |_| {
        let _ = run_count.get();
        let env = env_memo.get();
        let iters = iterations.get();
        CANONICAL_STRATEGY_PLANS
            .iter()
            .filter_map(|plan| try_run_monte_carlo_race_simulation(plan, &env, iters).ok())
            .collect::<Vec<_>>()
    });

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="STRATEGY: READY"
                location="MONZA 53-LAP MONTE CARLO"
                badge_text="STOCHASTIC SIM"
                badge_label="TIRE DEGRADATION"
                badge_href="/telemetry"
            />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap items-center gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Gold>"MOTORSPORT // MONTE CARLO"</VoxelBadge>
                        <VoxelBadge tone=VoxelBadgeTone::Cyan>"53-LAP MONZA MODEL"</VoxelBadge>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">
                        "RACE STRATEGY SIMULATOR"
                    </h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300 max-w-3xl bg-black/40 p-3 border-l-2 border-amber-400">
                        "Compare 1-stop and 2-stop compound sequences under nonlinear thermal tire degradation, fuel burn, cliff penalties, and deterministic Safety Car sampling."
                    </p>
                </header>

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 min-w-0">
                    <VoxelPanel
                        material=VoxelPanelMaterial::Deepslate
                        title="RACE PARAMETERS"
                        title_lamp=VoxelLampTone::Cyan
                        class="lg:col-span-4 min-w-0"
                    >
                        <div class="space-y-4 font-mono text-xs">
                            <h2 class="font-pixel text-[11px] text-white uppercase">"Environment Controls"</h2>
                            <label class="block space-y-1">
                                <span class="flex justify-between text-zinc-300">
                                    <span>"Track Temperature"</span>
                                    <span class="text-amber-300">{move || format!("{:.0} C", track_temp.get())}</span>
                                </span>
                                <input
                                    type="range" min="18" max="58" step="1"
                                    class="w-full accent-amber-400"
                                    prop:value=move || track_temp.get().to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            let _ = track_temp.try_set(v);
                                        }
                                    }
                                />
                            </label>
                            <label class="block space-y-1">
                                <span class="flex justify-between text-zinc-300">
                                    <span>"Pit Lane Loss"</span>
                                    <span class="text-cyan-300">{move || format!("{:.1} s", pit_loss.get())}</span>
                                </span>
                                <input
                                    type="range" min="14" max="32" step="0.5"
                                    class="w-full accent-cyan-400"
                                    prop:value=move || pit_loss.get().to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            let _ = pit_loss.try_set(v);
                                        }
                                    }
                                />
                            </label>
                            <label class="block space-y-1">
                                <span class="flex justify-between text-zinc-300">
                                    <span>"Safety Car Prob / Lap"</span>
                                    <span class="text-emerald-300">{move || format!("{:.1}%", sc_prob.get() * 100.0)}</span>
                                </span>
                                <input
                                    type="range" min="0" max="0.08" step="0.004"
                                    class="w-full accent-emerald-400"
                                    prop:value=move || sc_prob.get().to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            let _ = sc_prob.try_set(v);
                                        }
                                    }
                                />
                            </label>
                            <label class="block space-y-1">
                                <span class="flex justify-between text-zinc-300">
                                    <span>"Monte Carlo Runs"</span>
                                    <span class="text-white">{move || format!("{}", iterations.get())}</span>
                                </span>
                                <select
                                    class="w-full bg-[#101216] border border-[#3f4756] p-1.5 text-zinc-100"
                                    prop:value=move || iterations.get().to_string()
                                    on:change=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<usize>() {
                                            let _ = iterations.try_set(v);
                                        }
                                    }
                                >
                                    <option value="100">"100 runs"</option>
                                    <option value="250">"250 runs"</option>
                                    <option value="500">"500 runs"</option>
                                    <option value="1000">"1,000 runs"</option>
                                </select>
                            </label>
                            <button
                                type="button"
                                data-testid="strategy-run-btn"
                                on:click=move |_| { let _ = run_count.try_update(|n| *n += 1); }
                                class="voxel-btn voxel-btn-gold w-full py-2.5 text-[10px] font-pixel"
                            >
                                "RUN MONTE CARLO SIM"
                            </button>
                            <div class="text-[10px] text-zinc-400">
                                {move || format!("Deterministic LCG seed 42 · Execution #{}", run_count.get())}
                            </div>
                        </div>
                    </VoxelPanel>

                    <div class="lg:col-span-8 space-y-5 min-w-0">
                        <VoxelPanel
                            material=VoxelPanelMaterial::Carbon
                            title="STRATEGY COMPARISON MATRIX"
                            title_lamp=VoxelLampTone::Emerald
                        >
                            {move || {
                                let summaries = all_summaries.get();
                                let sel = selected_id.get();
                                let active = summaries
                                    .iter()
                                    .find(|s| s.strategy_id == sel)
                                    .or_else(|| summaries.first())
                                    .cloned();
                                let max_win = summaries.iter().map(|s| s.win_probability_pct).max().unwrap_or(100).max(1);
                                view! {
                                    <div class="space-y-5">
                                        <h2 class="font-pixel text-[11px] text-white uppercase">"Win Probability & Total Race Time"</h2>
                                        <div class="overflow-x-auto max-w-full">
                                            <table class="w-full min-w-[540px] text-left font-mono text-xs border-collapse">
                                                <thead>
                                                    <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px] uppercase">
                                                        <th class="py-2 pr-3">"Strategy"</th>
                                                        <th class="py-2 pr-3">"Stops"</th>
                                                        <th class="py-2 pr-3">"Det. Time"</th>
                                                        <th class="py-2 pr-3">"Mean +/- SD"</th>
                                                        <th class="py-2">"Win %"</th>
                                                    </tr>
                                                </thead>
                                                <tbody>
                                                    {summaries.iter().map(|s| {
                                                        let id = s.strategy_id.clone();
                                                        let is_sel = s.strategy_id == sel;
                                                        view! {
                                                            <tr
                                                                on:click=move |_| { let _ = selected_id.try_set(id.clone()); }
                                                                class=if is_sel {
                                                                    "border-b border-amber-400/60 bg-amber-950/20 cursor-pointer"
                                                                } else {
                                                                    "border-b border-[#222730] hover:bg-white/5 cursor-pointer"
                                                                }
                                                            >
                                                                <td class="py-2 pr-3 text-white">{s.strategy_name.clone()}</td>
                                                                <td class="py-2 pr-3 text-zinc-300">{s.pit_stops_count}</td>
                                                                <td class="py-2 pr-3 text-cyan-300">{s.deterministic_total_time_formatted.clone()}</td>
                                                                <td class="py-2 pr-3 text-zinc-300">{format!("{:.1}s +/- {:.1}s", s.stochastic_mean_time_sec, s.stochastic_std_dev_sec)}</td>
                                                                <td class="py-2 text-emerald-300 font-bold">{format!("{}%", s.win_probability_pct)}</td>
                                                            </tr>
                                                        }
                                                    }).collect_view()}
                                                </tbody>
                                            </table>
                                        </div>

                                        <div class="space-y-2">
                                            <h3 class="font-pixel text-[10px] text-amber-300 uppercase">"Distribution Histogram (Win Probability)"</h3>
                                            <div class="bg-[#0e1015] border border-[#2d333d] p-2">
                                                <svg viewBox="0 0 600 160" class="w-full h-auto max-w-full block" role="img" aria-label="Strategy win probability histogram">
                                                    {summaries.iter().enumerate().map(|(i, s)| {
                                                        let y = 16 + i * 34;
                                                        let w = ((s.win_probability_pct as f64 / max_win as f64) * 340.0).max(8.0);
                                                        let fill = if s.strategy_id == sel { "#f59e0b" } else { "#22d3ee" };
                                                        let label = s.strategy_id.replace('_', " ");
                                                        let pct = format!("{}%", s.win_probability_pct);
                                                        view! {
                                                            <g>
                                                                <text x="8" y={y + 15} fill="#d4d4d8" font-size="10" font-family="monospace">{label}</text>
                                                                <rect x="190" y={y} width={format!("{w:.1}")} height="22" fill={fill} />
                                                                <text x={format!("{:.1}", 198.0 + w)} y={y + 15} fill="#ffffff" font-size="10" font-family="monospace">{pct}</text>
                                                            </g>
                                                        }
                                                    }).collect_view()}
                                                </svg>
                                            </div>
                                        </div>

                                        {active.map(|sum| {
                                            let min_t = sum.laps_data.iter().map(|l| l.net_lap_time_sec).fold(f64::INFINITY, f64::min);
                                            let max_t = sum.laps_data.iter().map(|l| l.net_lap_time_sec).fold(f64::NEG_INFINITY, f64::max);
                                            let span = (max_t - min_t).max(1.0);
                                            let bars = sum.laps_data.clone();
                                            view! {
                                                <div class="space-y-2">
                                                    <h3 class="font-pixel text-[10px] text-cyan-300 uppercase">
                                                        {format!("53-Lap Pace Curve — {}", sum.strategy_name)}
                                                    </h3>
                                                    <div class="bg-[#0e1015] border border-[#2d333d] p-2">
                                                        <svg viewBox="0 0 600 150" class="w-full h-auto max-w-full block" role="img" aria-label="53-lap pace and pit stop curve">
                                                            {bars.into_iter().map(|lap| {
                                                                let x = 20.0 + (lap.lap.saturating_sub(1) as f64) * 10.6;
                                                                let h = (((lap.net_lap_time_sec - min_t) / span) * 105.0 + 15.0).clamp(8.0, 125.0);
                                                                let y = 135.0 - h;
                                                                let color = if lap.is_pit_in_lap { "#fbbf24" } else { compound_color(lap.compound) };
                                                                view! {
                                                                    <rect x={format!("{x:.1}")} y={format!("{y:.1}")} width="7" height={format!("{h:.1}")} fill={color} opacity="0.88" />
                                                                }
                                                            }).collect_view()}
                                                            <text x="20" y="147" fill="#94a3b8" font-size="8" font-family="monospace">"Lap 1"</text>
                                                            <text x="538" y="147" fill="#94a3b8" font-size="8" font-family="monospace">"Lap 53"</text>
                                                        </svg>
                                                    </div>
                                                    <div class="font-mono text-[10px] text-zinc-400">
                                                        {format!("Best: {:.2}s · Worst: {:.2}s · Pit-in laps highlighted in amber", sum.stochastic_best_time_sec, sum.stochastic_worst_time_sec)}
                                                    </div>
                                                </div>
                                            }
                                        })}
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
