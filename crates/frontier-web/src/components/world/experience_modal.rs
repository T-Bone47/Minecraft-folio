use crate::components::world::bridge::{InboundCommand, WorldUiState, dispatch_command};
use crate::components::world::modal_frame::WorldModalFrame;
use frontier_core::frontier_director::{get_all_experiences, get_experience_by_id};
use leptos::prelude::*;
use serde_json::Value;

fn str_val(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

#[cfg(target_arch = "wasm32")]
fn clear_showcase_timeout(timeout_handle: RwSignal<Option<i32>>) {
    if let Some(id) = timeout_handle.try_get_untracked().flatten() {
        if let Some(win) = web_sys::window() {
            win.clear_timeout_with_handle(id);
        }
        let _ = timeout_handle.try_set(None);
    }
}

#[cfg(target_arch = "wasm32")]
fn schedule_showcase_tick(
    ui: WorldUiState,
    tick_gen: RwSignal<u64>,
    timeout_handle: RwSignal<Option<i32>>,
    expected_gen: u64,
) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    clear_showcase_timeout(timeout_handle);
    let cb = Closure::once_into_js(move || {
        let _ = timeout_handle.try_set(None);
        if tick_gen.try_get_untracked() != Some(expected_gen) {
            return;
        }
        let active = ui.showcase_active.try_get_untracked().unwrap_or(false);
        let playing = ui.showcase_playing.try_get_untracked().unwrap_or(false);
        let inspector = ui.inspector_open.try_get_untracked().unwrap_or(false);
        if !active || !playing || inspector {
            return;
        }
        let exp_id = ui.active_experience_id.get_untracked();
        let Some(exp) =
            get_experience_by_id(&exp_id).or_else(|| get_experience_by_id("motorsport"))
        else {
            return;
        };
        let steps = exp
            .get("presentationSteps")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if steps.is_empty() {
            return;
        }
        let idx = ui.showcase_step.get_untracked().min(steps.len() - 1);
        let step = &steps[idx];
        let base_dur = step
            .get("durationSec")
            .and_then(Value::as_f64)
            .unwrap_or(15.0) as f32;
        let cadence = if ui.showcase_recruiter_fast.get_untracked() {
            0.65_f32
        } else {
            1.0_f32
        };
        let effective_dur = (base_dur * cadence).max(2.0);
        let next_elapsed =
            ui.showcase_elapsed_s.get_untracked() + 0.1 * ui.showcase_speed.get_untracked();
        if next_elapsed >= effective_dur {
            ui.showcase_elapsed_s.set(0.0);
            if idx + 1 >= steps.len() {
                let layer = str_val(step, "associatedEvidenceLayer");
                let target = if layer.is_empty() {
                    String::from("problem")
                } else {
                    layer
                };
                ui.showcase_active.set(false);
                ui.showcase_playing.set(false);
                ui.active_evidence_layer.set(target);
                ui.inspector_open.set(true);
                return;
            }
            ui.showcase_step.set(idx + 1);
        } else {
            ui.showcase_elapsed_s.set(next_elapsed);
        }
        schedule_showcase_tick(ui, tick_gen, timeout_handle, expected_gen);
    });
    if let Some(win) = web_sys::window()
        && let Ok(id) = win
            .set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), 100)
    {
        let _ = timeout_handle.try_set(Some(id));
    }
}

#[component]
pub fn ExperienceSelectionModal(ui: WorldUiState) -> impl IntoView {
    let filter = RwSignal::new(String::from("ALL"));

    let experiences = get_all_experiences();

    view! {
        <Show when=move || ui.experience_modal_open.get()>
            <WorldModalFrame
                aria_label="Select Engineering Demonstration"
                overlay_class="fixed inset-0 z-[110] flex items-center justify-center bg-black/85 backdrop-blur-md p-3 sm:p-6 overflow-hidden font-sans"
                panel_class="relative w-full max-w-5xl max-h-[92vh] flex flex-col bg-[#171A20] text-[#C8CDD2] border border-[#C8CDD2]/30 shadow-2xl overflow-hidden"
            >
                    <header class="px-5 sm:px-7 py-4 bg-[#121418] border-b border-[#C8CDD2]/20 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                        <div class="space-y-1">
                            <div class="font-mono text-[10px] text-[#D71D35] font-bold uppercase tracking-wider">
                                "FRONTIER DIRECTOR 2.0 // CURATED SHOWCASES"
                            </div>
                            <h2 id="director-modal-title" class="text-xl sm:text-2xl font-bold text-white tracking-tight">
                                "Select Engineering Demonstration"
                            </h2>
                        </div>
                        <div class="flex items-center gap-3">
                            <label class="flex items-center gap-2 cursor-pointer bg-[#1c2027] border border-[#C8CDD2]/20 px-3 py-1.5 text-xs font-mono">
                                <input
                                    type="checkbox"
                                    prop:checked=move || ui.showcase_recruiter_fast.get()
                                    on:change=move |ev| ui.showcase_recruiter_fast.set(event_target_checked(&ev))
                                />
                                <span class="text-white">"60s Recruiter Path"</span>
                            </label>
                            <button
                                type="button"
                                on:click=move |_| ui.experience_modal_open.set(false)
                                class="px-2.5 py-1 text-zinc-300 hover:text-white border border-zinc-700"
                                aria-label="Close modal"
                            >
                                "X"
                            </button>
                        </div>
                    </header>

                    <div class="px-5 sm:px-7 py-2.5 bg-[#14171d] border-b border-[#C8CDD2]/15 flex items-center gap-2 overflow-x-auto">
                        {[
                            ("ALL", "All Tracks"),
                            ("motorsport", "Motorsport & Simulation"),
                            ("ai-ml", "AI / Machine Learning"),
                            ("systems", "Distributed Systems"),
                        ]
                            .into_iter()
                            .map(|(id, label)| {
                                let id_cmp = id.to_string();
                                let id_set = id.to_string();
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| filter.set(id_set.clone())
                                        class=move || {
                                            if filter.get() == id_cmp {
                                                "px-3 py-1 text-xs font-mono bg-[#D71D35] text-white font-semibold whitespace-nowrap"
                                            } else {
                                                "px-3 py-1 text-xs font-mono bg-[#1c2027] text-zinc-300 hover:text-white whitespace-nowrap"
                                            }
                                        }
                                    >
                                        {label}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>

                    <div class="flex-1 overflow-y-auto p-5 sm:p-7 space-y-4">
                        {move || {
                            let f = filter.get();
                            experiences
                                .iter()
                                .filter(|exp| f == "ALL" || str_val(exp, "id") == f)
                                .map(|exp| {
                                    let exp_id = str_val(exp, "id");
                                    let exp_id_proof = exp_id.clone();
                                    let exp_id_show = exp_id.clone();
                                    let fac_id = str_val(exp, "primaryFacilityId");
                                    let fac_id_go = fac_id.clone();
                                    let badge = str_val(exp, "badge");
                                    let title = str_val(exp, "title");
                                    let subtitle = str_val(exp, "subtitle");
                                    let takeaway = str_val(exp, "recruiterTakeaway");
                                    let dur = exp
                                        .get("estimatedDurationSec")
                                        .and_then(Value::as_u64)
                                        .unwrap_or(60);
                                    let metrics = exp
                                        .get("keyMetrics")
                                        .and_then(Value::as_array)
                                        .cloned()
                                        .unwrap_or_default();
                                    view! {
                                        <article class="bg-[#1c2027] border border-[#C8CDD2]/20 p-5 space-y-4">
                                            <div class="flex flex-col md:flex-row md:items-start justify-between gap-4">
                                                <div class="space-y-2 max-w-2xl">
                                                    <div class="flex items-center gap-2 flex-wrap font-mono text-[10px]">
                                                        <span class="font-bold text-cyan-300 bg-cyan-950/60 px-2 py-0.5 border border-cyan-500/40">
                                                            {badge}
                                                        </span>
                                                        <span class="text-zinc-400">{format!("~{dur}s GUIDED SHOWCASE")}</span>
                                                    </div>
                                                    <h3 class="text-lg font-bold text-white">{title}</h3>
                                                    <p class="text-xs text-zinc-300 leading-relaxed">{subtitle}</p>
                                                </div>
                                                <div class="grid grid-cols-2 gap-2 sm:min-w-[240px] bg-[#121418] border border-zinc-800 p-3">
                                                    {metrics
                                                        .into_iter()
                                                        .take(4)
                                                        .map(|m| {
                                                            view! {
                                                                <div>
                                                                    <div class="text-[9px] font-mono text-zinc-400 uppercase">{str_val(&m, "label")}</div>
                                                                    <div class="text-sm font-mono font-bold text-white">{str_val(&m, "value")}</div>
                                                                </div>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </div>
                                            </div>
                                            <div class="bg-[#13161c] border-l-2 border-[#D71D35] px-3 py-2 text-xs text-zinc-300">
                                                <span class="font-mono text-[#D71D35] font-bold mr-1">"Recruiter Takeaway:"</span>
                                                {takeaway}
                                            </div>
                                            <div class="flex flex-wrap items-center justify-between gap-2 pt-2 border-t border-zinc-800">
                                                <span class="text-[11px] font-mono text-zinc-400">
                                                    {format!("Anchor: {}", fac_id.to_uppercase())}
                                                </span>
                                                <div class="flex flex-wrap items-center gap-2">
                                                    <button
                                                        type="button"
                                                        on:click=move |_| {
                                                            ui.experience_modal_open.set(false);
                                                            ui.active_facility_id.set(Some(fac_id_go.clone()));
                                                            dispatch_command(InboundCommand::FlyToFacility(fac_id_go.clone()));
                                                        }
                                                        class="px-3 py-1.5 font-mono text-xs text-zinc-200 bg-[#15181f] hover:bg-[#252b36] border border-zinc-700"
                                                    >
                                                        "WALK FACILITY"
                                                    </button>
                                                    <button
                                                        type="button"
                                                        on:click=move |_| {
                                                            ui.experience_modal_open.set(false);
                                                            ui.active_experience_id.set(exp_id_proof.clone());
                                                            ui.active_evidence_layer.set(String::from("problem"));
                                                            ui.inspector_open.set(true);
                                                        }
                                                        class="px-3 py-1.5 font-mono text-xs text-cyan-300 bg-cyan-950/60 hover:bg-cyan-900/60 border border-cyan-500/40 font-bold"
                                                    >
                                                        "INSPECT PROOF"
                                                    </button>
                                                    <button
                                                        type="button"
                                                        on:click=move |_| {
                                                            ui.experience_modal_open.set(false);
                                                            ui.active_experience_id.set(exp_id_show.clone());
                                                            ui.showcase_step.set(0);
                                                            ui.showcase_elapsed_s.set(0.0);
                                                            ui.showcase_playing.set(true);
                                                            ui.showcase_active.set(true);
                                                        }
                                                        class="px-4 py-1.5 font-mono text-xs text-white bg-[#D71D35] hover:bg-[#b01428] font-bold"
                                                    >
                                                        "START SHOWCASE"
                                                    </button>
                                                </div>
                                            </div>
                                        </article>
                                    }
                                })
                                .collect_view()
                        }}
                    </div>
            </WorldModalFrame>
        </Show>
    }
}

#[component]
pub fn CinematicPresentationEngine(ui: WorldUiState) -> impl IntoView {
    #[cfg(target_arch = "wasm32")]
    {
        let tick_gen = RwSignal::new(0_u64);
        let timeout_handle = RwSignal::new(Option::<i32>::None);

        Effect::new(move |_| {
            let active = ui.showcase_active.get();
            let step_idx = ui.showcase_step.get();
            let exp_id = ui.active_experience_id.get();
            let inspector = ui.inspector_open.get();
            if active
                && !inspector
                && let Some(exp) =
                    get_experience_by_id(&exp_id).or_else(|| get_experience_by_id("motorsport"))
                && let Some(steps) = exp.get("presentationSteps").and_then(Value::as_array)
                && let Some(step) = steps.get(step_idx)
            {
                let fac = str_val(step, "highlightedFacilityId");
                if !fac.is_empty() {
                    ui.active_facility_id.set(Some(fac.clone()));
                    dispatch_command(InboundCommand::FlyToFacility(fac));
                }
            }
        });

        Effect::new(move |_| {
            let active = ui.showcase_active.get();
            let playing = ui.showcase_playing.get();
            let inspector = ui.inspector_open.get();
            let next_gen = tick_gen.get_untracked().wrapping_add(1);
            tick_gen.set(next_gen);
            clear_showcase_timeout(timeout_handle);
            if active && playing && !inspector {
                schedule_showcase_tick(ui, tick_gen, timeout_handle, next_gen);
            }
        });

        on_cleanup(move || {
            let _ = tick_gen.try_update(|g| *g = g.wrapping_add(1));
            clear_showcase_timeout(timeout_handle);
        });
    }

    view! {
        <Show when=move || ui.showcase_active.get() && !ui.inspector_open.get()>
            {move || {
                let exp_id = ui.active_experience_id.get();
                let exp = get_experience_by_id(&exp_id)
                    .or_else(|| get_experience_by_id("motorsport"))?;
                let steps = exp
                    .get("presentationSteps")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let total = steps.len().max(1);
                let step_idx = ui.showcase_step.get().min(total.saturating_sub(1));
                let step = steps.get(step_idx).cloned().unwrap_or(Value::Null);
                let layer = str_val(&step, "associatedEvidenceLayer");
                let layer_open = if layer.is_empty() {
                    String::from("problem")
                } else {
                    layer
                };
                let layer_skip = layer_open.clone();
                let badge = str_val(exp, "badge");
                let phase = str_val(&step, "phase").to_uppercase();
                let title = str_val(&step, "title");
                let hook = str_val(&step, "hook");
                let narrative = str_val(&step, "narrative");
                let details = step
                    .get("technicalDetails")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(Value::as_str)
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let base_dur = step
                    .get("durationSec")
                    .and_then(Value::as_f64)
                    .unwrap_or(15.0) as f32;
                let effective_dur = move || {
                    let cadence = if ui.showcase_recruiter_fast.get() {
                        0.65_f32
                    } else {
                        1.0_f32
                    };
                    (base_dur * cadence).max(2.0)
                };

                Some(view! {
                    <div
                        data-testid="director-showcase"
                        class="fixed inset-0 z-[100] pointer-events-none flex flex-col justify-between p-4 sm:p-6 font-sans"
                    >
                        <header class="flex flex-wrap items-center justify-between gap-2 pointer-events-auto bg-[#171A20]/95 backdrop-blur-md border border-[#C8CDD2]/30 px-4 py-2.5 max-w-4xl mx-auto w-full shadow-2xl">
                            <div class="flex items-center gap-2 font-mono text-xs">
                                <span class="w-2.5 h-2.5 rounded-full bg-[#D71D35]"></span>
                                <span class="font-bold text-white uppercase">{badge}</span>
                                <span class="text-zinc-500">"|"</span>
                                <span class="text-zinc-300">{format!("STEP {} OF {total}", step_idx + 1)}</span>
                            </div>
                            <div class="flex items-center gap-2">
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        let next = match ui.showcase_speed.get_untracked() {
                                            s if (s - 1.0).abs() < 0.01 => 1.5,
                                            s if (s - 1.5).abs() < 0.01 => 2.0,
                                            _ => 1.0,
                                        };
                                        ui.showcase_speed.set(next);
                                    }
                                    class="px-2 py-1 bg-[#121418] text-zinc-200 text-[11px] font-mono border border-zinc-700"
                                >
                                    {move || format!("{:.1}x", ui.showcase_speed.get())}
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        ui.showcase_active.set(false);
                                        ui.showcase_playing.set(false);
                                        ui.active_evidence_layer.set(layer_open.clone());
                                        ui.inspector_open.set(true);
                                    }
                                    class="px-3 py-1 font-mono text-xs bg-cyan-950/80 text-cyan-300 border border-cyan-500/40 font-bold"
                                >
                                    "INSPECT PROOF"
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        ui.showcase_active.set(false);
                                        ui.showcase_playing.set(false);
                                        dispatch_command(InboundCommand::EnterExplore);
                                    }
                                    class="px-2 py-1 text-zinc-300 hover:text-white border border-zinc-700"
                                    aria-label="Exit showcase"
                                >
                                    "X"
                                </button>
                            </div>
                        </header>

                        <div class="pointer-events-auto max-w-4xl mx-auto w-full bg-[#171A20]/95 backdrop-blur-md border border-[#C8CDD2]/35 p-4 sm:p-6 shadow-2xl space-y-3 text-[#C8CDD2]">
                            <div class="flex flex-wrap items-center justify-between gap-2 border-b border-zinc-800 pb-2">
                                <div class="flex items-center gap-2">
                                    <span class="px-2 py-0.5 text-[10px] font-mono font-bold uppercase bg-[#D71D35] text-white">
                                        {phase}
                                    </span>
                                    <h2 class="text-base sm:text-lg font-bold text-white">{title}</h2>
                                </div>
                                <span class="text-[11px] font-mono text-zinc-400">
                                    {move || {
                                        let rem = (effective_dur() - ui.showcase_elapsed_s.get())
                                            .max(0.0)
                                            .ceil() as u32;
                                        format!("{rem}s remaining")
                                    }}
                                </span>
                            </div>
                            <div class="text-sm font-semibold text-cyan-300">{hook}</div>
                            <p class="text-xs sm:text-sm text-zinc-300 leading-relaxed">{narrative}</p>
                            <div class="grid grid-cols-1 md:grid-cols-3 gap-2 font-mono text-[11px]">
                                {details
                                    .into_iter()
                                    .map(|d| {
                                        view! {
                                            <div class="bg-[#121418] border border-zinc-800 p-2 text-zinc-200">
                                                {format!("> {d}")}
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                            <div class="h-1.5 w-full bg-zinc-800 overflow-hidden">
                                <div
                                    class="h-full bg-[#D71D35]"
                                    style=move || {
                                        let pct = ((ui.showcase_elapsed_s.get() / effective_dur()) * 100.0)
                                            .clamp(0.0, 100.0);
                                        format!("width:{pct:.0}%")
                                    }
                                ></div>
                            </div>
                            <div class="flex flex-wrap items-center justify-between gap-2 pt-1 text-xs font-mono">
                                <div class="flex items-center gap-2">
                                    <button
                                        type="button"
                                        disabled={step_idx == 0}
                                        on:click=move |_| {
                                            ui.showcase_elapsed_s.set(0.0);
                                            ui.showcase_step.set(step_idx.saturating_sub(1));
                                        }
                                        class="px-2.5 py-1 bg-[#121418] border border-zinc-700 text-white disabled:opacity-40"
                                    >
                                        "PREV"
                                    </button>
                                    <button
                                        type="button"
                                        on:click=move |_| ui.showcase_playing.update(|v| *v = !*v)
                                        class="px-3 py-1 bg-[#D71D35] text-white font-bold"
                                    >
                                        {move || if ui.showcase_playing.get() { "PAUSE" } else { "RESUME" }}
                                    </button>
                                    <button
                                        type="button"
                                        disabled={step_idx + 1 >= total}
                                        on:click=move |_| {
                                            ui.showcase_elapsed_s.set(0.0);
                                            ui.showcase_step.set((step_idx + 1).min(total - 1));
                                        }
                                        class="px-2.5 py-1 bg-[#121418] border border-zinc-700 text-white disabled:opacity-40"
                                    >
                                        "NEXT"
                                    </button>
                                </div>
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        ui.showcase_active.set(false);
                                        ui.showcase_playing.set(false);
                                        ui.active_evidence_layer.set(layer_skip.clone());
                                        ui.inspector_open.set(true);
                                    }
                                    class="text-cyan-300 hover:text-white font-bold"
                                >
                                    "SKIP TO EVIDENCE ->"
                                </button>
                            </div>
                        </div>
                    </div>
                })
            }}
        </Show>
    }
}
