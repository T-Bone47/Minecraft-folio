use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::status_bar::RedstoneStatusBar;
use crate::components::voxel_ui::{
    VoxelBadge, VoxelBadgeTone, VoxelLampTone, VoxelPanel, VoxelPanelMaterial,
};
use frontier_core::silicon::{canonical_circuits, evaluate_circuit};
use leptos::prelude::*;
use std::collections::BTreeMap;

fn default_inputs(circuit_id: &str) -> BTreeMap<String, bool> {
    canonical_circuits()
        .iter()
        .find(|c| c.id == circuit_id)
        .map(|c| {
            c.inputs
                .iter()
                .map(|p| (p.id.clone(), p.default_value))
                .collect()
        })
        .unwrap_or_default()
}

#[component]
pub fn SiliconPage() -> impl IntoView {
    let circuits = canonical_circuits();
    let active_id = RwSignal::new(circuits[0].id.clone());
    let pin_state = RwSignal::new(default_inputs(&circuits[0].id));
    let view_tab = RwSignal::new(String::from("truth"));

    let active_circuit = Memo::new(move |_| {
        let id = active_id.get();
        circuits
            .iter()
            .find(|c| c.id == id)
            .cloned()
            .unwrap_or_else(|| circuits[0].clone())
    });

    view! {
        <div class="technical-grid-bg min-h-screen flex flex-col text-zinc-100 overflow-x-hidden">
            <PortfolioNav />
            <RedstoneStatusBar
                status="SILICON: LIVE"
                location="REDSTONE TO SILICON LAB"
                badge_text="4 CIRCUITS"
                badge_label="BOOLEAN LOGIC"
                badge_href="/forge"
            />
            <main id="main-content" class="flex-1 w-full max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8 space-y-6 min-w-0">
                <header class="space-y-3">
                    <div class="flex flex-wrap items-center gap-2">
                        <VoxelBadge tone=VoxelBadgeTone::Amber>"HARDWARE // REDSTONE TO SILICON"</VoxelBadge>
                        <VoxelBadge tone=VoxelBadgeTone::Emerald>"4 BOOLEAN INTERLOCKS"</VoxelBadge>
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow uppercase">
                        "VOXEL SILICON LAB"
                    </h1>
                    <p class="font-mono text-xs sm:text-sm text-zinc-300 max-w-3xl bg-black/40 p-3 border-l-2 border-amber-400">
                        "Interactive Boolean logic circuits linking Redstone gate primitives directly to automotive safety interlocks, F1 DRS permissives, ring-buffer eviction guards, and a 4-bit ALU."
                    </p>
                </header>

                <section class="space-y-3">
                    <h2 class="font-pixel text-xs text-amber-300 uppercase">"Select Circuit"</h2>
                    <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
                        {circuits
                            .iter()
                            .map(|c| {
                                let id = c.id.clone();
                                let id_cmp = c.id.clone();
                                let name = c.name.clone();
                                let latency = c.latency_budget_microseconds;
                                view! {
                                    <button
                                        type="button"
                                        data-testid=format!("silicon-circuit-{}", c.id)
                                        on:click=move |_| {
                                            let _ = active_id.try_set(id.clone());
                                            let _ = pin_state.try_set(default_inputs(&id));
                                        }
                                        class=move || if active_id.get() == id_cmp {
                                            "text-left p-3 border-2 border-amber-400 bg-[#251f10] transition-colors min-w-0"
                                        } else {
                                            "text-left p-3 border-2 border-[#3f4756] bg-[#16181e] hover:border-zinc-400 transition-colors min-w-0"
                                        }
                                    >
                                        <div class="font-pixel text-[10px] text-white uppercase leading-snug">{name}</div>
                                        <div class="font-mono text-[10px] text-cyan-300 mt-1">{format!("Budget: {latency} us")}</div>
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </section>

                {move || {
                    let c = active_circuit.get();
                    let inputs = pin_state.get();
                    let eval = evaluate_circuit(&c.id, &inputs);
                    let outputs = eval.as_ref().map(|e| e.outputs.clone()).unwrap_or_default();
                    let n_in = c.inputs.len().max(1);
                    let n_out = c.outputs.len().max(1);
                    let svg_h = ((n_in.max(n_out)) * 34 + 36).max(150);
                    let gate_cy = svg_h / 2;

                    view! {
                        <VoxelPanel
                            material=VoxelPanelMaterial::Carbon
                            title=c.name.clone()
                            title_lamp=VoxelLampTone::Amber
                        >
                            <div class="space-y-5 min-w-0">
                                <div class="space-y-1">
                                    <h2 class="font-pixel text-xs sm:text-sm text-white uppercase">{c.name.clone()}</h2>
                                    <p class="font-mono text-xs text-zinc-300 leading-relaxed">{c.description.clone()}</p>
                                </div>

                                <div class="grid grid-cols-1 lg:grid-cols-12 gap-5 min-w-0">
                                    <div class="lg:col-span-5 space-y-3 min-w-0">
                                        <h3 class="font-pixel text-[10px] text-cyan-300 uppercase">"Input Pin Switches"</h3>
                                        <div class="space-y-2">
                                            {c.inputs.iter().map(|pin| {
                                                let pid = pin.id.clone();
                                                let pid_btn = pin.id.clone();
                                                let on = inputs.get(&pid).copied().unwrap_or(false);
                                                view! {
                                                    <button
                                                        type="button"
                                                        on:click=move |_| {
                                                            let _ = pin_state.try_update(|map| {
                                                                let cur = map.get(&pid_btn).copied().unwrap_or(false);
                                                                map.insert(pid_btn.clone(), !cur);
                                                            });
                                                        }
                                                        class=if on {
                                                            "w-full flex items-center justify-between gap-2 p-2.5 border-2 border-emerald-400 bg-[#0d2818] font-mono text-xs text-left"
                                                        } else {
                                                            "w-full flex items-center justify-between gap-2 p-2.5 border-2 border-[#3f4756] bg-[#121418] font-mono text-xs text-left"
                                                        }
                                                    >
                                                        <span class="min-w-0">
                                                            <span class="font-pixel text-[9px] text-white block truncate">{pin.label.clone()}</span>
                                                            <span class="text-[10px] text-zinc-400 block truncate">{pin.name.clone()}</span>
                                                        </span>
                                                        <span class=if on { "text-emerald-300 font-bold shrink-0" } else { "text-zinc-500 shrink-0" }>
                                                            {if on { "HIGH (1)" } else { "LOW (0)" }}
                                                        </span>
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>

                                    <div class="lg:col-span-7 space-y-3 min-w-0">
                                        <h3 class="font-pixel text-[10px] text-amber-300 uppercase">"Live Redstone-to-Silicon Schematic"</h3>
                                        <div class="bg-[#0e1015] border border-[#2d333d] p-2">
                                            <svg
                                                viewBox=format!("0 0 560 {svg_h}")
                                                class="w-full h-auto max-w-full block"
                                                role="img"
                                                aria-label="Interactive silicon gate schematic"
                                            >
                                                {c.inputs.iter().enumerate().map(|(i, pin)| {
                                                    let y = 28 + i * 34;
                                                    let on = inputs.get(&pin.id).copied().unwrap_or(false);
                                                    let stroke = if on { "#34d399" } else { "#475569" };
                                                    view! {
                                                        <g>
                                                            <rect x="12" y={y - 10} width="132" height="20" fill="#161b24" stroke={stroke} stroke-width="2" />
                                                            <text x="18" y={y + 4} fill={if on { "#6ee7b7" } else { "#94a3b8" }} font-size="9" font-family="monospace">{pin.label.clone()}</text>
                                                            <line x1="144" y1={y} x2="220" y2={gate_cy} stroke={stroke} stroke-width="2" />
                                                        </g>
                                                    }
                                                }).collect_view()}
                                                <rect x="220" y={gate_cy - 34} width="120" height="68" fill="#1e2430" stroke="#f59e0b" stroke-width="2.5" />
                                                <text x="280" y={gate_cy - 6} text-anchor="middle" fill="#fcd34d" font-size="10" font-family="monospace">"LOGIC CORE"</text>
                                                <text x="280" y={gate_cy + 12} text-anchor="middle" fill="#94a3b8" font-size="9" font-family="monospace">{format!("{} us", c.latency_budget_microseconds)}</text>
                                                {c.outputs.iter().enumerate().map(|(i, pin)| {
                                                    let y = 28 + i * 34;
                                                    let on = outputs.get(&pin.id).copied().unwrap_or(false);
                                                    let stroke = if on { "#fbbf24" } else { "#475569" };
                                                    view! {
                                                        <g>
                                                            <line x1="340" y1={gate_cy} x2="404" y2={y} stroke={stroke} stroke-width="2" />
                                                            <rect x="404" y={y - 10} width="144" height="20" fill={if on { "#451a03" } else { "#161b24" }} stroke={stroke} stroke-width="2" />
                                                            <text x="412" y={y + 4} fill={if on { "#fde68a" } else { "#94a3b8" }} font-size="9" font-family="monospace">{format!("{}: {}", pin.label, if on { "1" } else { "0" })}</text>
                                                        </g>
                                                    }
                                                }).collect_view()}
                                            </svg>
                                        </div>
                                    </div>
                                </div>

                                <div class="flex flex-wrap gap-2 border-b border-[#2d333d] pb-2">
                                    {[("truth", "TRUTH TABLE"), ("firmware", "C++ FIRMWARE"), ("derivation", "DERIVATION & REDSTONE")]
                                        .into_iter()
                                        .map(|(tab_id, label)| {
                                            let tid = tab_id.to_string();
                                            let tid_cmp = tab_id.to_string();
                                            view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| { let _ = view_tab.try_set(tid.clone()); }
                                                    class=move || if view_tab.get() == tid_cmp {
                                                        "voxel-btn voxel-btn-gold px-3 py-1.5 text-[10px] font-pixel"
                                                    } else {
                                                        "voxel-btn px-3 py-1.5 text-[10px] font-pixel"
                                                    }
                                                >
                                                    {label}
                                                </button>
                                            }
                                        })
                                        .collect_view()}
                                </div>

                                {move || {
                                    let tab = view_tab.get();
                                    let c = active_circuit.get();
                                    let inputs = pin_state.get();
                                    if tab == "firmware" {
                                        view! {
                                            <div class="space-y-2">
                                                <h3 class="font-pixel text-[10px] text-emerald-300 uppercase">"Embedded ECU Firmware (C++)"</h3>
                                                <pre class="bg-[#0b0d12] border border-[#2d333d] p-4 font-mono text-xs text-cyan-200 overflow-x-auto max-w-full whitespace-pre-wrap break-words">
                                                    {c.ecu_firmware_cpp.clone()}
                                                </pre>
                                            </div>
                                        }.into_any()
                                    } else if tab == "derivation" {
                                        view! {
                                            <div class="space-y-4 font-mono text-xs">
                                                <div class="p-3 bg-[#101216] border border-[#2d333d] space-y-1">
                                                    <h3 class="font-pixel text-[10px] text-amber-300 uppercase">"Boolean Formula"</h3>
                                                    <div class="text-cyan-200 break-all">{c.boolean_formula.clone()}</div>
                                                </div>
                                                <div class="p-3 bg-[#101216] border border-[#2d333d] space-y-1">
                                                    <h3 class="font-pixel text-[10px] text-emerald-300 uppercase">"Physical Governing Equation"</h3>
                                                    <div class="text-emerald-200 break-all">{c.physical_equation.clone()}</div>
                                                </div>
                                                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-2">
                                                    {c.redstone_components.into_iter().map(|n| view! {
                                                        <div class="p-2.5 bg-[#121418] border border-[#2d333d]">
                                                            <div class="font-pixel text-[9px] text-white uppercase">{n.label}</div>
                                                            <div class="text-[10px] text-amber-300 mt-1">{n.redstone_equivalent}</div>
                                                            <div class="text-[10px] text-zinc-400">{n.role}</div>
                                                        </div>
                                                    }).collect_view()}
                                                </div>
                                            </div>
                                        }.into_any()
                                    } else {
                                        // Always keep the C++ symbol visible in DOM via concise reference line while defaulting to truth table
                                        view! {
                                            <div class="space-y-4">
                                                <div class="overflow-x-auto max-w-full">
                                                    <table class="w-full min-w-[560px] text-left font-mono text-xs border-collapse">
                                                        <thead>
                                                            <tr class="border-b border-[#3f4756] text-zinc-400 text-[10px] uppercase">
                                                                {c.inputs.iter().map(|p| view! {
                                                                    <th class="py-2 pr-2">{p.label.clone()}</th>
                                                                }).collect_view()}
                                                                {c.outputs.iter().map(|p| view! {
                                                                    <th class="py-2 pr-2 text-amber-300">{p.label.clone()}</th>
                                                                }).collect_view()}
                                                                <th class="py-2">"Condition"</th>
                                                            </tr>
                                                        </thead>
                                                        <tbody>
                                                            {c.truth_table.iter().map(|row| {
                                                                let matches = c.inputs.iter().all(|p| row.inputs.get(&p.id) == inputs.get(&p.id));
                                                                view! {
                                                                    <tr class=if matches {
                                                                        "border-b border-emerald-400 bg-emerald-950/30"
                                                                    } else {
                                                                        "border-b border-[#222730]"
                                                                    }>
                                                                        {c.inputs.iter().map(|p| {
                                                                            let v = row.inputs.get(&p.id).copied().unwrap_or(false);
                                                                            view! { <td class=if v { "py-2 pr-2 text-emerald-300" } else { "py-2 pr-2 text-zinc-500" }>{if v { "1" } else { "0" }}</td> }
                                                                        }).collect_view()}
                                                                        {c.outputs.iter().map(|p| {
                                                                            let v = row.outputs.get(&p.id).copied().unwrap_or(false);
                                                                            view! { <td class=if v { "py-2 pr-2 text-amber-300 font-bold" } else { "py-2 pr-2 text-zinc-500" }>{if v { "1" } else { "0" }}</td> }
                                                                        }).collect_view()}
                                                                        <td class="py-2 text-zinc-300">{row.condition_label.clone().unwrap_or_default()}</td>
                                                                    </tr>
                                                                }
                                                            }).collect_view()}
                                                        </tbody>
                                                    </table>
                                                </div>
                                                <details class="bg-[#0b0d12] border border-[#2d333d] p-3">
                                                    <summary class="cursor-pointer font-pixel text-[9px] text-cyan-300 uppercase">
                                                        "Embedded C++ Firmware & Derivation Equations"
                                                    </summary>
                                                    <pre class="mt-2 font-mono text-xs text-cyan-200 overflow-x-auto max-w-full whitespace-pre-wrap break-words">
                                                        {c.ecu_firmware_cpp.clone()}
                                                    </pre>
                                                    <div class="mt-2 font-mono text-[11px] text-amber-200 break-all">{c.boolean_formula.clone()}</div>
                                                </details>
                                            </div>
                                        }.into_any()
                                    }
                                }}
                            </div>
                        </VoxelPanel>
                    }
                }}
            </main>
            <PortfolioFooter />
        </div>
    }
}
