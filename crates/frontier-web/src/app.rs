use crate::components::ambient::{CursorTelemetryFX, MinecraftAtmosphere};
use crate::components::cli_modal::GlobalQuakeTerminal;
use crate::components::nav::render_static_for_path;
use crate::router::{FrontierRoutes, HomePageBody};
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

/// Renders a static shell HTML snapshot matching `<App />` element ordering for host tests.
pub fn render_shell_contract_html(path: &str) -> String {
    let nav_html = render_static_for_path(path);
    Owner::new().with(|| {
        provide_app_state();
        let skip = view! { <SkipLink /> }.to_html();
        let ambient = r#"<div data-ambient="minecraft-atmosphere" aria-hidden="true"></div>"#;
        let cursor = r#"<canvas data-ambient="cursor-telemetry-fx" aria-hidden="true"></canvas>"#;
        let cli_pill = r#"<button id="cli-trigger-btn" type="button" aria-expanded="false">CLI SHELL [~]</button>"#;
        let home_body = view! { <HomePageBody /> }.to_html();
        format!("{skip}{ambient}{cursor}{cli_pill}<div class=\"relative z-10 min-h-screen\"><div class=\"min-h-screen flex flex-col\">{nav_html}{home_body}</div></div>")
    })
}
