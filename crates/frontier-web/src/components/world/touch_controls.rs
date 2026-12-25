use crate::components::world::bridge::{
    InboundCommand, TouchInputState, WorldUiState, dispatch_command, map_facility_to_station_id,
};
use leptos::prelude::*;

fn set_touch_flag(ui: WorldUiState, key: &'static str, pressed: bool) {
    let mut next = ui.touch_state.get_untracked();
    next.look_x = 0.0;
    next.look_y = 0.0;
    match key {
        "left" => next.left = pressed,
        "forward" => next.forward = pressed,
        "backward" => next.backward = pressed,
        "right" => next.right = pressed,
        "jump" => next.jump = pressed,
        "sprint" => next.sprint = pressed,
        _ => {}
    }
    ui.touch_state.set(next);
    dispatch_command(InboundCommand::SetTouchInput(next));
}

fn dispatch_touch_look_delta(ui: WorldUiState, dx: f32, dy: f32) {
    let mut base = ui.touch_state.get_untracked();
    base.look_x = 0.0;
    base.look_y = 0.0;
    ui.touch_state.set(base);
    let one_shot = TouchInputState {
        look_x: dx,
        look_y: dy,
        ..base
    };
    dispatch_command(InboundCommand::SetTouchInput(one_shot));
}

#[component]
pub fn TouchControls(ui: WorldUiState) -> impl IntoView {
    let drag_active = RwSignal::new(false);
    let last_x = RwSignal::new(0.0_f64);
    let last_y = RwSignal::new(0.0_f64);

    let buttons: &[(&'static str, &'static str)] = &[
        ("left", "<"),
        ("forward", "^"),
        ("backward", "v"),
        ("right", ">"),
        ("jump", "Jump"),
        ("sprint", "Run"),
    ];

    let on_view_toggle = move |_| {
        if ui.telemetry.get_untracked().drive.active {
            dispatch_command(InboundCommand::ToggleCockpit);
        } else {
            dispatch_command(InboundCommand::TogglePerspective);
        }
    };

    let on_interact = move |_| {
        let prompt = ui.telemetry.get_untracked().station_prompt;
        if let Some(p) = prompt {
            let station = map_facility_to_station_id(&p.facility_id);
            ui.active_station_modal.set(Some(station.to_string()));
        } else {
            dispatch_command(InboundCommand::InteractNearest);
        }
    };

    view! {
        <Show when=move || ui.is_coarse_pointer.get() && !ui.show_boot.get()>
            <div class=move || {
                if ui.telemetry.get().drive.active {
                    "frontier-touch driving-touch pointer-events-auto"
                } else {
                    "frontier-touch pointer-events-auto"
                }
            }>
                <div class="grid grid-cols-3 gap-1.5">
                    {buttons
                        .iter()
                        .map(|(key, label)| {
                            let k = *key;
                            let lbl = *label;
                            view! {
                                <button
                                    type="button"
                                    aria-label={k}
                                    style="touch-action:none;"
                                    on:pointerdown=move |e| {
                                        e.prevent_default();
                                        set_touch_flag(ui, k, true);
                                    }
                                    on:pointerup=move |_| set_touch_flag(ui, k, false)
                                    on:pointercancel=move |_| set_touch_flag(ui, k, false)
                                    on:pointerleave=move |_| set_touch_flag(ui, k, false)
                                    on:touchstart=move |e| {
                                        e.prevent_default();
                                        set_touch_flag(ui, k, true);
                                    }
                                    on:touchend=move |_| set_touch_flag(ui, k, false)
                                    on:touchcancel=move |_| set_touch_flag(ui, k, false)
                                >
                                    {move || {
                                        if k == "jump" && ui.telemetry.get().drive.active {
                                            "Brake"
                                        } else {
                                            lbl
                                        }
                                    }}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
                <button
                    type="button"
                    aria-label="Switch perspective"
                    on:click=on_view_toggle
                >
                    "View"
                </button>
                <button
                    type="button"
                    aria-label="Drag to look"
                    style="touch-action:none;"
                    on:pointerdown=move |e: web_sys::PointerEvent| {
                        #[cfg(target_arch = "wasm32")]
                        {
                            use wasm_bindgen::JsCast;
                            if let Some(el) = e
                                .current_target()
                                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                            {
                                let _ = el.set_pointer_capture(e.pointer_id());
                            }
                        }
                        drag_active.set(true);
                        last_x.set(f64::from(e.client_x()));
                        last_y.set(f64::from(e.client_y()));
                    }
                    on:pointermove=move |e: web_sys::PointerEvent| {
                        if !drag_active.get_untracked() {
                            return;
                        }
                        let nx = f64::from(e.client_x());
                        let ny = f64::from(e.client_y());
                        let dx = (nx - last_x.get_untracked()) * 0.004;
                        let dy = (ny - last_y.get_untracked()) * 0.004;
                        last_x.set(nx);
                        last_y.set(ny);
                        dispatch_touch_look_delta(ui, dx as f32, dy as f32);
                    }
                    on:pointerup=move |_| drag_active.set(false)
                    on:pointercancel=move |_| drag_active.set(false)
                    on:pointerleave=move |_| drag_active.set(false)
                    on:lostpointercapture=move |_| drag_active.set(false)
                >
                    "Drag to look"
                </button>
                <button type="button" on:click=on_interact>
                    "Interact"
                </button>
            </div>
        </Show>
    }
}
