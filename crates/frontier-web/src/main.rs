use frontier_data::SITE_IDENTITY;
use leptos::prelude::*;
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::path;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(
    inline_js = "export async function loadAndMountWorld(canvasId) { const mod = await import('/static-bridge/world-loader.js'); return await mod.mountFrontierWorld(canvasId); } export function parkWorldCanvas() { if (typeof window.__frontierParkWorldCanvas === 'function') { window.__frontierParkWorldCanvas(); } }"
)]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn loadAndMountWorld(canvas_id: &str) -> Result<JsValue, JsValue>;
    fn parkWorldCanvas();
}

#[component]
fn HomePage() -> impl IntoView {
    view! {
        <main id="main-content" class="chrome-shell" data-testid="frontier-shell">
            <header class="chrome-panel">
                <p class="chrome-kicker">"CHROME ERA INDUSTRIAL COMMAND CONSOLE"</p>
                <h1 class="chrome-title">{SITE_IDENTITY.title}</h1>
                <p class="chrome-subtitle">{frontier_core::summary_banner()}</p>
                <div class="chrome-metrics">
                    <span class="chrome-badge">{format!("{} SYSTEMS", SITE_IDENTITY.systems_count)}</span>
                    <span class="chrome-badge">{format!("{} FACILITIES", SITE_IDENTITY.facilities_count)}</span>
                </div>
                <div class="chrome-actions">
                    <A href="/world" attr:class="chrome-btn-primary">"ENTER 3D WORLD"</A>
                </div>
            </header>
        </main>
    }
}

#[component]
fn WorldPage() -> impl IntoView {
    let (status_text, set_status_text) = signal(String::from("INITIALIZING BEVY WEBGL2 WORLD..."));

    Effect::new(move |_| {
        wasm_bindgen_futures::spawn_local(async move {
            match loadAndMountWorld("frontier-world-canvas").await {
                Ok(_) => {
                    let _ = set_status_text
                        .try_set(String::from("3D WORLD ACTIVE (WEBGL2 + RAPIER3D)"));
                }
                Err(err) => {
                    let _ = set_status_text.try_set(format!("WORLD MOUNT ERROR: {err:?}"));
                }
            }
        });
    });

    on_cleanup(move || {
        parkWorldCanvas();
    });

    view! {
        <main id="main-content" class="chrome-shell" data-testid="frontier-world-shell">
            <header class="chrome-toolbar">
                <A href="/" attr:class="chrome-btn-secondary">"BACK TO CONSOLE"</A>
                <div
                    data-testid="world-mount-status"
                    data-world-ready="false"
                    class="chrome-status"
                >
                    {move || status_text.get()}
                </div>
            </header>
            <section class="world-stage">
                <canvas
                    id="frontier-world-canvas"
                    width="960"
                    height="540"
                    class="world-canvas"
                ></canvas>
            </section>
        </main>
    }
}

#[component]
fn App() -> impl IntoView {
    view! {
        <Router>
            <Routes fallback=|| view! { <HomePage /> }>
                <Route path=path!("/") view=HomePage />
                <Route path=path!("/world") view=WorldPage />
            </Routes>
        </Router>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
