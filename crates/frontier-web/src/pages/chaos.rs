use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelLampTone, VoxelPanel, VoxelPanelMaterial, VoxelStatusLamp,
};
use frontier_core::chaos::{
    CHAOS_SCENARIOS, RING_BUFFER_CAPACITY, evaluate_chaos_state, generate_chaos_logs,
};
use leptos::prelude::*;

#[component]
pub fn ChaosPage() -> impl IntoView {
    let active_scenario_id = RwSignal::new(String::from(CHAOS_SCENARIOS[1].id));
    let event_rate = RwSignal::new(CHAOS_SCENARIOS[1].params.event_rate);
    let latency_ms = RwSignal::new(CHAOS_SCENARIOS[1].params.latency_ms);
    let packet_drop_pct = RwSignal::new(CHAOS_SCENARIOS[1].params.packet_drop_pct);
    let cpu_delay_ms = RwSignal::new(CHAOS_SCENARIOS[1].params.cpu_delay_ms);

    let metrics = Memo::new(move |_| {
        evaluate_chaos_state(
            event_rate.get(),
            latency_ms.get(),
            packet_drop_pct.get(),
            cpu_delay_ms.get(),
        )
    });

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="CHAOS LAB: ARMED"
                location="RING BUFFER STRESS CONSOLE"
                badge_text="10,000 EPS"
                badge_label="BOUNDED MEMORY"
                badge_href="/silicon"
            />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap items-center gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Red>"SYSTEMS DEFENSE // FAULT INJECTION"</VoxelBadge>
                        <VoxelBadge tone=VoxelBadgeTone::Amber>{format!("RING CAP: {RING_BUFFER_CAPACITY}")}</VoxelBadge>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">
                        "CHAOS STRESS LAB"
                    </h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300 max-w-3xl bg-black/40 p-3 border-l-2 border-red-500">
                        "Inject burst floods up to 10,000 events/sec, network jitter, packet drops, and CPU stalls. Verify O(1) bounded memory and monotonic invariants in real time."
                    </p>
                </header>

                <section class="space-y-3">
                    <h2 class="font-pixel text-xs text-amber-300 uppercase">"4 Fault-Injection Scenarios"</h2>
                    <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
                        {CHAOS_SCENARIOS
                            .iter()
                            .map(|sc| {
                                let id = sc.id.to_string();
                                let id_cmp = sc.id.to_string();
                                let params = sc.params;
                                view! {
                                    <button
                                        type="button"
                                        data-scenario-id=sc.id
                                        on:click=move |_| {
                                            let _ = active_scenario_id.try_set(id.clone());
                                            let _ = event_rate.try_set(params.event_rate);
                                            let _ = latency_ms.try_set(params.latency_ms);
                                            let _ = packet_drop_pct.try_set(params.packet_drop_pct);
                                            let _ = cpu_delay_ms.try_set(params.cpu_delay_ms);
                                        }
                                        class=move || if active_scenario_id.get() == id_cmp {
                                            "text-left p-3 border-2 border-red-400 bg-[#261113] transition-colors min-w-0"
                                        } else {
                                            "text-left p-3 border-2 border-[#3f4756] bg-[#16181e] hover:border-zinc-400 transition-colors min-w-0"
                                        }
                                    >
                                        <div class="font-pixel text-[10px] text-white uppercase">{sc.name}</div>
                                        <div class="font-mono text-[10px] text-amber-300 mt-1">{sc.subtitle}</div>
                                        <div class="font-mono text-[9px] text-zinc-500 mt-1">{sc.id}</div>
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>

                <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 min-w-0">
                    <VoxelPanel
                        material=VoxelPanelMaterial::Deepslate
                        title="INJECTION PARAMETERS"
                        title_lamp=VoxelLampTone::Redstone
                        class="lg:col-span-5 min-w-0"
                    >
                        <div class="space-y-4 font-mono text-xs">
                            <h2 class="font-pixel text-[11px] text-white uppercase">"Fault Sliders"</h2>
                            <label class="block space-y-1">
                                <span class="flex justify-between text-zinc-300">
                                    <span>"Event Rate"</span>
                                    <span class="text-red-300">{move || format!("{:.0} ev/s", event_rate.get())}</span>
                                </span>
                                <input type="range" min="0" max="10000" step="250" class="w-full accent-red-500"
                                    prop:value=move || event_rate.get().to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() { let _ = event_rate.try_set(v); }
                                    }
                                />
                            </label>
                            <label class="block space-y-1">
                                <span class="flex justify-between text-zinc-300">
                                    <span>"Network Latency"</span>
                                    <span class="text-amber-300">{move || format!("{:.0} ms", latency_ms.get())}</span>
                                </span>
                                <input type="range" min="0" max="1000" step="10" class="w-full accent-amber-400"
                                    prop:value=move || latency_ms.get().to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() { let _ = latency_ms.try_set(v); }
                                    }
                                />
                            </label>
                            <label class="block space-y-1">
                                <span class="flex justify-between text-zinc-300">
                                    <span>"Packet Drop Rate"</span>
                                    <span class="text-cyan-300">{move || format!("{:.0}%", packet_drop_pct.get())}</span>
                                </span>
                                <input type="range" min="0" max="50" step="1" class="w-full accent-cyan-400"
                                    prop:value=move || packet_drop_pct.get().to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() { let _ = packet_drop_pct.try_set(v); }
                                    }
                                />
                            </label>
                            <label class="block space-y-1">
                                <span class="flex justify-between text-zinc-300">
                                    <span>"CPU Frame Delay"</span>
                                    <span class="text-emerald-300">{move || format!("{:.0} ms", cpu_delay_ms.get())}</span>
                                </span>
                                <input type="range" min="0" max="40" step="1" class="w-full accent-emerald-400"
                                    prop:value=move || cpu_delay_ms.get().to_string()
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() { let _ = cpu_delay_ms.try_set(v); }
                                    }
                                />
                            </label>
                        </div>
                    </VoxelPanel>

                    <VoxelPanel
                        material=VoxelPanelMaterial::Carbon
                        title="RING BUFFER & INVARIANTS"
                        title_lamp=VoxelLampTone::Emerald
                        class="lg:col-span-7 min-w-0"
                    >
                        {move || {
                            let m = metrics.get();
                            let active_name = CHAOS_SCENARIOS
                                .iter()
                                .find(|s| s.id == active_scenario_id.get())
                                .map(|s| s.name);
                            let logs = generate_chaos_logs(&m, active_name);
                            let bar_w = (m.ring_buffer_usage_pct / 100.0 * 520.0).clamp(4.0, 520.0);
                            let bar_color = if m.ring_buffer_usage_pct > 85.0 { "#ef4444" } else if m.ring_buffer_usage_pct > 55.0 { "#f59e0b" } else { "#10b981" };
                            view! {
                                <div class="space-y-4 font-mono">
                                    <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
                                        <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                            <div class="text-[9px] text-zinc-400">"STATUS"</div>
                                            <div class="font-pixel text-[10px] text-amber-300 mt-1 break-all">{m.recovery_status.clone()}</div>
                                        </div>
                                        <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                            <div class="text-[9px] text-zinc-400">"P50 / P99 LAT"</div>
                                            <div class="font-pixel text-[11px] text-cyan-300 mt-1">{format!("{:.0}/{:.0}ms", m.p50_latency_ms, m.p99_latency_ms)}</div>
                                        </div>
                                        <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                            <div class="text-[9px] text-zinc-400">"HEAP ALLOC"</div>
                                            <div class="font-pixel text-[11px] text-emerald-300 mt-1">{format!("{:.2} MB", m.heap_allocated_mb)}</div>
                                            <div class="text-[9px] text-zinc-500">"<= 48.0 MB cap"</div>
                                        </div>
                                        <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                            <div class="text-[9px] text-zinc-400">"DROP / PROC"</div>
                                            <div class="font-pixel text-[10px] text-white mt-1">{format!("{:.0}/{:.0}", m.dropped_frames_count, m.processed_frames_count)}</div>
                                        </div>
                                    </div>

                                    <div class="bg-[#0e1015] border border-[#2d333d] p-2">
                                        <svg viewBox="0 0 560 54" class="w-full h-auto max-w-full block" role="img" aria-label="Ring buffer occupancy gauge">
                                            <text x="16" y="16" fill="#d4d4d8" font-size="10" font-family="monospace">{format!("Ring Buffer Occupancy: {:.0}% ({RING_BUFFER_CAPACITY} slots)", m.ring_buffer_usage_pct)}</text>
                                            <rect x="16" y="24" width="520" height="18" fill="#1e222b" stroke="#3f4756" />
                                            <rect x="16" y="24" width={format!("{bar_w:.1}")} height="18" fill={bar_color} />
                                        </svg>
                                    </div>

                                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-2 text-xs">
                                        <div class="p-2 bg-[#121418] border border-[#2d333d]">
                                            <VoxelStatusLamp tone=if m.invariants.monotonic_time { VoxelLampTone::Emerald } else { VoxelLampTone::Redstone } label="Monotonic Time" />
                                        </div>
                                        <div class="p-2 bg-[#121418] border border-[#2d333d]">
                                            <VoxelStatusLamp tone=if m.invariants.bounded_memory { VoxelLampTone::Emerald } else { VoxelLampTone::Redstone } label="Bounded Memory <= 48MB" />
                                        </div>
                                        <div class="p-2 bg-[#121418] border border-[#2d333d]">
                                            <VoxelStatusLamp tone=if m.invariants.zero_nan_kinematics { VoxelLampTone::Emerald } else { VoxelLampTone::Redstone } label="Zero NaN Kinematics" />
                                        </div>
                                        <div class="p-2 bg-[#121418] border border-[#2d333d]">
                                            <VoxelStatusLamp tone=if m.invariants.dead_reckoning_continuity { VoxelLampTone::Emerald } else { VoxelLampTone::Amber } label="Dead-Reckoning Continuity" />
                                        </div>
                                    </div>

                                    <div class="space-y-1">
                                        <h3 class="font-pixel text-[10px] text-cyan-300 uppercase">"Deterministic Event Log"</h3>
                                        <div class="bg-[#0b0d12] border border-[#2d333d] p-3 space-y-1 text-[11px] text-emerald-300 overflow-x-auto max-w-full">
                                            {logs.into_iter().map(|line| view! { <div class="break-words">{line}</div> }).collect_view()}
                                        </div>
                                    </div>
                                </div>
                            }
                        }}
                    </VoxelPanel>
                </div>
            </main>
            <PortfolioFooter />
        </div>
    }
}
