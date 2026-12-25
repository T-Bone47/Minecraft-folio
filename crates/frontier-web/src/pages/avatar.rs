use crate::components::footer::PortfolioFooter;
use crate::components::nav::PortfolioNav;
use crate::components::world::avatar_fallback::AvatarFallback;
use crate::components::world::bridge::{InboundCommand, dispatch_command};
#[cfg(target_arch = "wasm32")]
use crate::components::world::bridge::{detect_reduced_motion, is_webgl2_available, js_interop};
use leptos::prelude::*;

#[cfg(target_arch = "wasm32")]
struct AvatarBridgeCallbacks {
    handle: js_sys::Object,
    _on_context_lost: wasm_bindgen::closure::Closure<dyn FnMut()>,
    _on_context_restored: wasm_bindgen::closure::Closure<dyn FnMut()>,
}

#[cfg(target_arch = "wasm32")]
fn build_avatar_callbacks(context_lost: RwSignal<bool>) -> AvatarBridgeCallbacks {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::JsValue;
    use wasm_bindgen::closure::Closure;

    let handle = js_sys::Object::new();
    let on_lost = Closure::<dyn FnMut()>::new(move || {
        let _ = context_lost.try_set(true);
    });
    let on_restored = Closure::<dyn FnMut()>::new(move || {
        let _ = context_lost.try_set(false);
    });
    let _ = js_sys::Reflect::set(
        &handle,
        &JsValue::from_str("onContextLost"),
        on_lost.as_ref().unchecked_ref(),
    );
    let _ = js_sys::Reflect::set(
        &handle,
        &JsValue::from_str("onContextRestored"),
        on_restored.as_ref().unchecked_ref(),
    );
    AvatarBridgeCallbacks {
        handle,
        _on_context_lost: on_lost,
        _on_context_restored: on_restored,
    }
}

#[component]
pub fn AvatarPage() -> impl IntoView {
    let angle = RwSignal::new(0.0_f64);
    let context_lost = RwSignal::new(false);
    let status_text = RwSignal::new(String::from("INITIALIZING 3D AVATAR STUDIO..."));

    let views: &[(&str, f64)] = &[
        ("Front", 0.0),
        ("Side", std::f64::consts::FRAC_PI_2),
        ("Back", std::f64::consts::PI),
    ];

    let set_view_angle = move |next_angle: f64| {
        angle.set(next_angle);
        dispatch_command(InboundCommand::SetAvatarAngle(next_angle as f32));
    };

    #[cfg(target_arch = "wasm32")]
    {
        let callbacks = StoredValue::new_local(Option::<AvatarBridgeCallbacks>::None);

        Effect::new(move |_| {
            if !is_webgl2_available() {
                context_lost.set(true);
                status_text.set(String::from("3D preview unavailable"));
                return;
            }
            let cb = build_avatar_callbacks(context_lost);
            let handle_clone = cb.handle.clone();
            callbacks.set_value(Some(cb));
            let rm = detect_reduced_motion();

            wasm_bindgen_futures::spawn_local(async move {
                match js_interop::loadAndStartAvatar("frontier-avatar-canvas", &handle_clone).await
                {
                    Ok(_) => {
                        let _ = status_text.try_set(String::from("LIVE 3D PREVIEW ACTIVE"));
                        dispatch_command(InboundCommand::SetReducedMotion(rm));
                        dispatch_command(InboundCommand::SetAvatarAngle(
                            angle.get_untracked() as f32
                        ));
                    }
                    Err(_) => {
                        let _ = context_lost.try_set(true);
                        let _ = status_text.try_set(String::from("3D preview unavailable"));
                    }
                }
            });
        });

        on_cleanup(move || {
            dispatch_command(InboundCommand::SetGameplayBlocked(true));
            js_interop::park_world_canvas_js();
            callbacks.set_value(None);
        });
    }

    view! {
        <div class="min-h-screen flex flex-col technical-grid-bg text-[#f4f4f5] overflow-x-hidden">
            <PortfolioNav />
            <main id="main-content" class="flex-1 max-w-4xl w-full mx-auto px-4 sm:px-6 py-8 space-y-6 font-mono">
                <nav class="flex flex-wrap gap-3 text-xs">
                    <a href="/world" class="underline text-cyan-300 hover:text-white">"<- Back to 3D world"</a>
                    <a href="/recruiter" class="underline text-amber-300 hover:text-white">"Recruiter view"</a>
                </nav>

                <header class="space-y-2">
                    <div class="font-pixel text-[9px] text-amber-300 tracking-widest">
                        "IDENTITY // CHROME ERA VOXEL RIG"
                    </div>
                    <h1 class="font-pixel text-xl sm:text-3xl text-white mc-text-shadow">
                        "ASISH Race Engineer"
                    </h1>
                    <p class="text-xs sm:text-sm text-zinc-300 leading-relaxed max-w-2xl">
                        "Inspect the voxel race engineer model rendered in real time via Bevy WebGL2, matching the third-person character and HQ statue across the campus."
                    </p>
                </header>

                <Show
                    when=move || !context_lost.get()
                    fallback=|| view! { <AvatarFallback /> }
                >
                    <section
                        aria-label="Interactive race engineer model"
                        class="border border-zinc-600 bg-zinc-950 p-3 sm:p-4 space-y-3"
                    >
                        <div class="flex flex-wrap items-center justify-between gap-2 text-[10px] text-zinc-400">
                            <span
                                data-testid="world-mount-status"
                                data-world-ready="false"
                            >
                                {move || status_text.get()}
                            </span>
                            <span class="text-emerald-400">"WEBGL2 STUDIO"</span>
                        </div>

                        <div
                            data-testid="avatar-preview"
                            data-angle=move || {
                                let a = angle.get();
                                if a == 0.0 {
                                    String::from("0")
                                } else {
                                    a.to_string()
                                }
                            }
                            style="height:480px;max-height:65vh;touch-action:none;"
                            class="w-full bg-[#171A20] border border-zinc-800 overflow-hidden"
                        >
                            <canvas
                                id="frontier-avatar-canvas"
                                width="768"
                                height="480"
                                class="w-full h-full block"
                            ></canvas>
                        </div>

                        <div class="flex flex-wrap gap-3 pt-1">
                            {views
                                .iter()
                                .map(|(label, a)| {
                                    let val = *a;
                                    view! {
                                        <button
                                            type="button"
                                            aria-pressed=move || {
                                                if (angle.get() - val).abs() < 1e-6 {
                                                    "true"
                                                } else {
                                                    "false"
                                                }
                                            }
                                            on:click=move |_| set_view_angle(val)
                                            class=move || {
                                                if (angle.get() - val).abs() < 1e-6 {
                                                    "border border-amber-300 bg-[#D71D35] text-white px-4 py-2 text-xs font-bold"
                                                } else {
                                                    "border border-zinc-500 bg-zinc-900 text-zinc-200 hover:text-white px-4 py-2 text-xs"
                                                }
                                            }
                                        >
                                            {*label}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>

                        <p class="text-xs text-zinc-300">
                            "Drag to orbit; scroll to zoom. Front, side and back controls also work with the keyboard."
                        </p>
                    </section>
                </Show>
            </main>
            <PortfolioFooter />
        </div>
    }
}
