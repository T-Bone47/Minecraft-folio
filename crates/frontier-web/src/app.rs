use crate::components::ambient::{CursorTelemetryFX, MinecraftAtmosphere};
use crate::components::cli_modal::GlobalQuakeTerminal;
use crate::router::FrontierRoutes;
use crate::state::provide_app_state;
use leptos::prelude::*;
use leptos_router::components::Router;

#[component]
pub fn SkipLink() -> impl IntoView {
    view! {
        <a
            href="#main-content"
            class="sr-only focus:not-sr-only focus:fixed focus:top-3 focus:left-3 focus:z-[100] focus:px-4 focus:py-2 focus:bg-[#ff8000] focus:text-black focus:font-mono focus:text-xs focus:border-2 focus:border-black"
        >
            "Skip to main content"
        </a>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_app_state();

    view! {
        <Router>
            // First focusable element on every page: must precede ambient FX, CLI pill, and nav.
            <SkipLink />
            <MinecraftAtmosphere />
            <CursorTelemetryFX />
            <GlobalQuakeTerminal />
            <div class="relative z-10 min-h-screen">
                <FrontierRoutes />
            </div>
        </Router>
    }
}
