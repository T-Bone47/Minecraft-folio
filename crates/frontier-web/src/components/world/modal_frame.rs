#[cfg(target_arch = "wasm32")]
use crate::components::focus;
#[cfg(target_arch = "wasm32")]
use crate::components::world::bridge::focus_world_canvas;
use leptos::html;
use leptos::prelude::*;

/// Shared accessible modal wrapper for all `/world` overlays:
/// captures the previously focused element, focuses the first visible control
/// inside the dialog, traps `Tab`/`Shift+Tab`, and restores focus on close.
#[component]
pub fn WorldModalFrame(
    #[prop(into)] aria_label: String,
    #[prop(into)] overlay_class: String,
    #[prop(into)] panel_class: String,
    children: Children,
) -> impl IntoView {
    let dialog_ref = NodeRef::<html::Div>::new();

    #[cfg(target_arch = "wasm32")]
    {
        let previous = StoredValue::new_local(focus::capture_active_element());

        Effect::new(move |_| {
            focus::focus_first_after_frame(dialog_ref);
        });

        let _trap = window_event_listener(leptos::ev::keydown, move |e: web_sys::KeyboardEvent| {
            if let Some(dialog) = dialog_ref.try_get_untracked().flatten() {
                focus::trap_tab_within_dialog(&e, &dialog);
            }
        });

        on_cleanup(move || {
            let prev = previous.try_get_value().flatten();
            if prev.as_ref().is_some_and(|el| el.is_connected()) {
                focus::focus_element_after_frame(prev);
            } else {
                focus_world_canvas();
            }
        });
    }

    view! {
        <div class={overlay_class}>
            <div
                node_ref=dialog_ref
                tabindex="-1"
                role="dialog"
                aria-modal="true"
                aria-label={aria_label}
                class={panel_class}
            >
                {children()}
            </div>
        </div>
    }
}
