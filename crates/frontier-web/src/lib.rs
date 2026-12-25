#![recursion_limit = "256"]

pub mod app;
pub mod components;
pub mod pages;
pub mod router;
pub mod state;

use leptos::prelude::*;

pub fn mount_app() {
    console_error_panic_hook::set_once();
    mount_to_body(app::App);
}
