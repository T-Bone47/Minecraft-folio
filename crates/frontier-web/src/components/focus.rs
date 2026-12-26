#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabTrapDecision {
    Block,
    FocusIndex(usize),
    AllowDefault,
}

/// Computes the next focus target when `Tab` / `Shift+Tab` fires inside a modal dialog.
pub fn decide_focus_trap_tab(
    focusable_count: usize,
    active_index: Option<usize>,
    shift_key: bool,
) -> TabTrapDecision {
    if focusable_count == 0 {
        return TabTrapDecision::Block;
    }
    let last = focusable_count - 1;
    match active_index {
        None => TabTrapDecision::FocusIndex(if shift_key { last } else { 0 }),
        Some(0) if shift_key => TabTrapDecision::FocusIndex(last),
        Some(idx) if !shift_key && idx == last => TabTrapDecision::FocusIndex(0),
        Some(_) => TabTrapDecision::AllowDefault,
    }
}

/// Returns `true` if a modal dialog (`[role="dialog"][aria-modal="true"]`) is currently mounted.
pub fn has_open_modal_dialog() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| {
                d.query_selector("[role=\"dialog\"][aria-modal=\"true\"]")
                    .ok()
            })
            .flatten()
            .is_some()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

#[cfg(target_arch = "wasm32")]
mod dom {
    use super::{TabTrapDecision, decide_focus_trap_tab};
    use leptos::html;
    use leptos::prelude::*;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;

    const FOCUSABLE_SELECTOR: &str = "a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex=\"-1\"])";

    fn visible_focusables(dialog: &web_sys::HtmlElement) -> Vec<web_sys::HtmlElement> {
        let Ok(list) = dialog.query_selector_all(FOCUSABLE_SELECTOR) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for i in 0..list.length() {
            if let Some(node) = list.item(i)
                && let Ok(el) = node.dyn_into::<web_sys::HtmlElement>()
            {
                let rect = el.get_bounding_client_rect();
                if rect.width() > 0.0 && rect.height() > 0.0 {
                    out.push(el);
                }
            }
        }
        out
    }

    pub fn capture_active_element() -> Option<web_sys::HtmlElement> {
        web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.active_element())
            .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
    }

    pub fn focus_element_after_frame(el: Option<web_sys::HtmlElement>) {
        let Some(target) = el else {
            return;
        };
        if let Some(win) = web_sys::window() {
            let cb = Closure::once_into_js(move || {
                let _ = target.focus();
            });
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }

    pub fn focus_first_after_frame(container_ref: NodeRef<html::Div>) {
        if let Some(win) = web_sys::window() {
            let cb = Closure::once_into_js(move || {
                if let Some(container) = container_ref.try_get_untracked().flatten() {
                    let focusables = visible_focusables(&container);
                    if let Some(first) = focusables.first() {
                        let _ = first.focus();
                    }
                }
            });
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }

    pub fn focus_button_after_frame(node_ref: NodeRef<html::Button>) {
        if let Some(win) = web_sys::window() {
            let cb = Closure::once_into_js(move || {
                if let Some(el) = node_ref.try_get_untracked().flatten() {
                    let _ = el.focus();
                }
            });
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }

    pub fn focus_input_after_frame(node_ref: NodeRef<html::Input>) {
        if let Some(win) = web_sys::window() {
            let cb = Closure::once_into_js(move || {
                if let Some(el) = node_ref.try_get_untracked().flatten() {
                    let _ = el.focus();
                }
            });
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }

    pub fn is_text_input_target(target: Option<web_sys::EventTarget>) -> bool {
        let Some(el) = target.and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) else {
            return false;
        };
        let tag = el.tag_name();
        tag == "INPUT" || tag == "TEXTAREA" || el.is_content_editable()
    }

    pub fn trap_tab_within_dialog(e: &web_sys::KeyboardEvent, dialog: &web_sys::HtmlElement) {
        if e.key() != "Tab" || e.default_prevented() {
            return;
        }
        let focusables = visible_focusables(dialog);
        let active_el = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.active_element());
        let active_index = active_el.as_ref().and_then(|active| {
            focusables
                .iter()
                .position(|el| el.is_same_node(Some(active)))
        });

        match decide_focus_trap_tab(focusables.len(), active_index, e.shift_key()) {
            TabTrapDecision::Block => e.prevent_default(),
            TabTrapDecision::FocusIndex(idx) => {
                e.prevent_default();
                if let Some(target) = focusables.get(idx) {
                    let _ = target.focus();
                }
            }
            TabTrapDecision::AllowDefault => {}
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use dom::{
    capture_active_element, focus_button_after_frame, focus_element_after_frame,
    focus_first_after_frame, focus_input_after_frame, is_text_input_target, trap_tab_within_dialog,
};
