#![recursion_limit = "256"]

pub mod app;
pub mod components;
pub mod pages;
pub mod router;
pub mod state;

use leptos::prelude::*;

pub fn mount_app() {
    console_error_panic_hook::set_once();
    #[cfg(target_arch = "wasm32")]
    if let Some(doc) = web_sys::window().and_then(|w| w.document())
        && let Some(shell) = doc.get_element_by_id("prerender-shell")
    {
        shell.remove();
    }
    mount_to_body(app::App);
}
