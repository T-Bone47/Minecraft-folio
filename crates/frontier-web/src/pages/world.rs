use crate::components::world::boot::WorldBootOverlay;
#[cfg(target_arch = "wasm32")]
use crate::components::world::bridge::{
    InboundCommand, TouchInputState, WorldBridgeTelemetry, detect_coarse_pointer,
    detect_reduced_motion, dispatch_command, exit_pointer_lock_if_active, is_webgl2_available,
    js_interop, map_facility_to_station_id,
};
use crate::components::world::bridge::{WorldQueryParams, WorldUiState};
use crate::components::world::fallback_2d::WorldFallback;
use crate::components::world::hud::WorldHUD;
use crate::state::AppState;
use leptos::prelude::*;

#[cfg(target_arch = "wasm32")]
struct WorldBridgeCallbacks {
    handle: js_sys::Object,
    _on_telemetry: wasm_bindgen::closure::Closure<dyn FnMut(wasm_bindgen::JsValue)>,
    _on_context_lost: wasm_bindgen::closure::Closure<dyn FnMut()>,
    _on_context_restored: wasm_bindgen::closure::Closure<dyn FnMut()>,
    _on_interact: wasm_bindgen::closure::Closure<dyn FnMut(wasm_bindgen::JsValue)>,
    _on_lap_complete: wasm_bindgen::closure::Closure<dyn FnMut(wasm_bindgen::JsValue)>,
}

#[cfg(target_arch = "wasm32")]
fn build_bridge_callbacks(ui: WorldUiState, app_state: AppState) -> WorldBridgeCallbacks {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;
    use wasm_bindgen::closure::Closure;

    let handle = js_sys::Object::new();

    let on_telemetry = Closure::<dyn FnMut(JsValue)>::new(move |val: JsValue| {
        if let Ok(json_str) = js_sys::JSON::stringify(&val)
            && let Some(text) = json_str.as_string()
            && let Ok(snap) = serde_json::from_str::<WorldBridgeTelemetry>(&text)
        {
            ui.record_telemetry_snapshot(snap);
        }
    });

    let on_context_lost = Closure::<dyn FnMut()>::new(move || {
        dispatch_command(InboundCommand::SetGameplayBlocked(true));
        let _ = ui
            .mount_status
            .try_set(String::from("2D FALLBACK ACTIVE (WEBGL CONTEXT LOST)"));
        let _ = ui.context_lost.try_set(true);
    });

    let on_context_restored = Closure::<dyn FnMut()>::new(move || {
        let _ = ui.context_lost.try_set(false);
        let _ = ui
            .mount_status
            .try_set(String::from("3D WORLD ACTIVE (WEBGL2 + RAPIER3D)"));
        let blocked = ui.is_gameplay_blocked_untracked(&app_state);
        dispatch_command(InboundCommand::SetGameplayBlocked(blocked));
        if !blocked {
            crate::components::world::bridge::focus_world_canvas();
        }
    });

    let on_interact = Closure::<dyn FnMut(JsValue)>::new(move |val: JsValue| {
        if let Ok(fac_id_val) = js_sys::Reflect::get(&val, &JsValue::from_str("facilityId"))
            && let Some(fac_id) = fac_id_val.as_string()
        {
            let station = map_facility_to_station_id(&fac_id);
            let _ = ui.active_station_modal.try_set(Some(station.to_string()));
        }
    });

    let on_lap_complete = Closure::<dyn FnMut(JsValue)>::new(move |val: JsValue| {
        let time_s = js_sys::Reflect::get(&val, &JsValue::from_str("time"))
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        let collisions = js_sys::Reflect::get(&val, &JsValue::from_str("collisions"))
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0) as u32;
        let sectors = js_sys::Reflect::get(&val, &JsValue::from_str("sectors"))
            .ok()
            .and_then(|v| js_sys::JSON::stringify(&v).ok())
            .and_then(|s| s.as_string())
            .and_then(|txt| serde_json::from_str::<Vec<f64>>(&txt).ok())
            .unwrap_or_else(|| vec![time_s * 0.25; 4]);
        ui.record_lap_complete(time_s, sectors, collisions);
    });

    let _ = js_sys::Reflect::set(
        &handle,
        &JsValue::from_str("onTelemetry"),
        on_telemetry.as_ref().unchecked_ref(),
    );
    let _ = js_sys::Reflect::set(
        &handle,
        &JsValue::from_str("onContextLost"),
        on_context_lost.as_ref().unchecked_ref(),
    );
    let _ = js_sys::Reflect::set(
        &handle,
        &JsValue::from_str("onContextRestored"),
        on_context_restored.as_ref().unchecked_ref(),
    );
    let _ = js_sys::Reflect::set(
        &handle,
        &JsValue::from_str("onInteract"),
        on_interact.as_ref().unchecked_ref(),
    );
    let _ = js_sys::Reflect::set(
        &handle,
        &JsValue::from_str("onLapComplete"),
        on_lap_complete.as_ref().unchecked_ref(),
    );

    WorldBridgeCallbacks {
        handle,
        _on_telemetry: on_telemetry,
        _on_context_lost: on_context_lost,
        _on_context_restored: on_context_restored,
        _on_interact: on_interact,
        _on_lap_complete: on_lap_complete,
    }
}

#[component]
pub fn WorldPage() -> impl IntoView {
    let app_state = expect_context::<AppState>();
    let params = WorldQueryParams::from_browser_location();
    let initial_quality = params.quality;
    let ui = WorldUiState::new(params);
    provide_context(ui);

    // Sync gameplay_blocked to Bevy whenever any modal, CLI, map, or boot state changes.
    #[cfg(target_arch = "wasm32")]
    Effect::new(move |_| {
        let blocked = ui.is_gameplay_blocked_tracked(&app_state);
        if blocked {
            exit_pointer_lock_if_active();
            ui.touch_state.set(TouchInputState::default());
            dispatch_command(InboundCommand::SetTouchInput(TouchInputState::default()));
        } else {
            crate::components::world::bridge::focus_world_canvas();
        }
        dispatch_command(InboundCommand::SetGameplayBlocked(blocked));
    });

    #[cfg(not(target_arch = "wasm32"))]
    let _ = &app_state;

    #[cfg(target_arch = "wasm32")]
    {
        use crate::components::focus;
        use crate::components::world::hotbar::activate_hotbar_slot;
        use crate::components::world::proof_inspector::LAYER_TABS;

        let callbacks = StoredValue::new_local(Option::<WorldBridgeCallbacks>::None);

        Effect::new(move |_| {
            ui.is_coarse_pointer.set(detect_coarse_pointer());
            let rm = detect_reduced_motion();
            ui.reduced_motion.set(rm);

            if !is_webgl2_available() {
                ui.context_lost.set(true);
                ui.mount_status
                    .set(String::from("2D FALLBACK ACTIVE (WEBGL2 UNAVAILABLE)"));
                return;
            }

            let cb = build_bridge_callbacks(ui, app_state);
            let handle_clone = cb.handle.clone();
            callbacks.set_value(Some(cb));
            let quality_str = initial_quality.as_str().to_string();

            wasm_bindgen_futures::spawn_local(async move {
                match js_interop::loadAndStartCampus(
                    "frontier-world-canvas",
                    &quality_str,
                    &handle_clone,
                )
                .await
                {
                    Ok(_) => {
                        let _ = ui
                            .mount_status
                            .try_set(String::from("3D WORLD ACTIVE (WEBGL2 + RAPIER3D)"));
                        dispatch_command(InboundCommand::SetReducedMotion(rm));
                        let blocked = ui.is_gameplay_blocked_untracked(&app_state);
                        dispatch_command(InboundCommand::SetGameplayBlocked(blocked));
                        if !blocked {
                            crate::components::world::bridge::focus_world_canvas();
                        }
                    }
                    Err(err) => {
                        let _ = ui
                            .mount_status
                            .try_set(format!("WORLD MOUNT ERROR: {err:?}"));
                        let _ = ui.context_lost.try_set(true);
                    }
                }
            });
        });

        let _keys = window_event_listener(leptos::ev::keydown, move |e: web_sys::KeyboardEvent| {
            if e.repeat() || focus::is_text_input_target(e.target()) {
                return;
            }
            let key = e.key();
            if key == "Escape" {
                if app_state.cli_open.try_get_untracked().unwrap_or(false) {
                    return;
                }
                if ui.close_top_overlay(&app_state) {
                    e.prevent_default();
                    e.stop_propagation();
                }
                return;
            }
            if app_state.cli_open.try_get_untracked().unwrap_or(false) {
                return;
            }
            if ui.show_boot.try_get_untracked().unwrap_or(false) {
                if ui.profile_modal_open.try_get_untracked().unwrap_or(false) {
                    return;
                }
                match key.as_str() {
                    "Enter" | " " | "e" | "E" => {
                        e.prevent_default();
                        ui.enter_world();
                    }
                    "p" | "P" => {
                        e.prevent_default();
                        ui.profile_modal_open.set(true);
                    }
                    "b" | "B" => {
                        e.prevent_default();
                        ui.boot_dirt_mode.update(|v| *v = !*v);
                    }
                    _ => {}
                }
                return;
            }
            if ui.inspector_open.try_get_untracked().unwrap_or(false) {
                if let Ok(n) = key.parse::<usize>()
                    && (1..=6).contains(&n)
                    && let Some((layer_id, _, _)) = LAYER_TABS.get(n - 1)
                {
                    ui.active_evidence_layer.set((*layer_id).to_string());
                }
                return;
            }
            if ui.telemetry.get_untracked().drive.active {
                return;
            }
            let blocked_now = ui.is_gameplay_blocked_untracked(&app_state);
            match key.as_str() {
                "m" | "M" => {
                    if app_state.minimap_open.get_untracked() {
                        app_state.minimap_open.set(false);
                        dispatch_command(InboundCommand::SetGameplayBlocked(
                            ui.is_gameplay_blocked_untracked(&app_state),
                        ));
                    } else if !blocked_now {
                        app_state.minimap_open.set(true);
                        dispatch_command(InboundCommand::SetGameplayBlocked(true));
                    }
                }
                "i" | "I" => {
                    if app_state.directory_open.get_untracked() {
                        app_state.directory_open.set(false);
                        dispatch_command(InboundCommand::SetGameplayBlocked(
                            ui.is_gameplay_blocked_untracked(&app_state),
                        ));
                    } else if !blocked_now {
                        app_state.directory_open.set(true);
                        dispatch_command(InboundCommand::SetGameplayBlocked(true));
                    }
                }
                "p" | "P" => {
                    if !blocked_now {
                        e.prevent_default();
                        ui.experience_modal_open.set(true);
                        dispatch_command(InboundCommand::SetGameplayBlocked(true));
                    }
                }
                "t" | "T" => {
                    if !blocked_now {
                        dispatch_command(InboundCommand::StartDroneTour);
                    }
                }
                "n" | "N" => {
                    if !blocked_now {
                        let next = match ui.telemetry.get_untracked().time_of_day {
                            crate::components::world::bridge::TimeOfDay::Day => {
                                crate::components::world::bridge::TimeOfDay::Sunset
                            }
                            crate::components::world::bridge::TimeOfDay::Sunset => {
                                crate::components::world::bridge::TimeOfDay::Night
                            }
                            crate::components::world::bridge::TimeOfDay::Night => {
                                crate::components::world::bridge::TimeOfDay::Day
                            }
                        };
                        app_state.set_time_of_day(next.into());
                        dispatch_command(InboundCommand::SetTimeOfDay(next));
                    }
                }
                "F3" => {
                    if !blocked_now {
                        e.prevent_default();
                        app_state.show_performance_hud.update(|v| *v = !*v);
                    }
                }
                k if k.len() == 1 => {
                    if !blocked_now
                        && let Ok(slot_num) = k.parse::<usize>()
                        && (1..=8).contains(&slot_num)
                    {
                        activate_hotbar_slot(slot_num - 1, ui, &app_state);
                    }
                }
                _ => {}
            }
        });

        on_cleanup(move || {
            let _ = app_state.minimap_open.try_set(false);
            let _ = app_state.directory_open.try_set(false);
            dispatch_command(InboundCommand::SetGameplayBlocked(true));
            js_interop::park_world_canvas_js();
            callbacks.set_value(None);
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = initial_quality;

    view! {
        <main
            id="main-content"
            class="relative min-h-screen w-full overflow-x-hidden bg-[#0a0b0e] text-[#f4f4f5]"
            data-testid="frontier-world-shell"
        >
            <div class="fixed top-1 left-1 z-[88] pointer-events-auto flex items-center gap-2 opacity-90">
                <a
                    href="/"
                    class="px-2 py-0.5 text-[9px] font-mono bg-[#171A20]/90 border border-[#525964] text-zinc-200 hover:text-white"
                >
                    "BACK TO CONSOLE"
                </a>
                <span
                    data-testid="world-mount-status"
                    data-world-ready="false"
                    class="px-2 py-0.5 text-[9px] font-mono bg-[#171A20]/90 border border-[#3d4450] text-zinc-300"
                >
                    {move || ui.mount_status.get()}
                </span>
            </div>

            <div
                class="fixed inset-0 z-0 w-screen h-screen bg-[#0a0b0e]"
                class:hidden=move || ui.context_lost.get()
            >
                <canvas
                    id="frontier-world-canvas"
                    width="960"
                    height="540"
                    tabindex="0"
                    class="world-canvas w-full h-full block outline-none"
                ></canvas>
            </div>

            <Show when=move || !ui.context_lost.get()>
                <WorldHUD ui=ui />
                <WorldBootOverlay ui=ui />
            </Show>

            <Show when=move || ui.context_lost.get()>
                <div class="relative z-[85] pt-10">
                    <WorldFallback />
                </div>
            </Show>
        </main>
    }
}
