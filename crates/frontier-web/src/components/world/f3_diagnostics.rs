use crate::components::world::bridge::{EYE_HEIGHT, WorldUiState};
use crate::state::AppState;
use leptos::prelude::*;

#[component]
pub fn F3Diagnostics(ui: WorldUiState) -> impl IntoView {
    let app_state = expect_context::<AppState>();

    view! {
        <Show when=move || app_state.show_performance_hud.get()>
            <aside
                aria-label="Engineering diagnostics"
                class="fixed top-4 right-4 z-[80] pointer-events-auto border border-[#3b82f6]/50 bg-[#09090b]/95 p-4 font-mono text-[11px] text-[#f4f4f5] shadow-2xl min-w-[250px]"
            >
                <div class="flex items-center justify-between border-b border-[#27272a] pb-2 mb-2 text-[#3b82f6] font-bold">
                    <span>"ENGINEERING DIAGNOSTICS [F3]"</span>
                    <button
                        type="button"
                        on:click=move |_| app_state.show_performance_hud.set(false)
                        class="text-[#a1a1aa] hover:text-white cursor-pointer px-1"
                        aria-label="Close diagnostics"
                    >
                        "X"
                    </button>
                </div>
                {move || {
                    let t = ui.telemetry.get();
                    let fps = t.fps.round() as i32;
                    let fps_class = if fps >= 55 {
                        "text-[#10b981] font-bold"
                    } else if fps >= 30 {
                        "text-[#f59e0b] font-bold"
                    } else {
                        "text-[#ef4444] font-bold"
                    };
                    let triangles = t.entity_count.saturating_mul(12);
                    let facility = ui
                        .active_facility_id
                        .get()
                        .unwrap_or_else(|| "CAMPUS".to_string());
                    view! {
                        <div class="space-y-1.5">
                            <div class="flex justify-between">
                                <span class="text-[#a1a1aa]">"FPS:"</span>
                                <span class={fps_class}>{fps}</span>
                            </div>
                            <div class="flex justify-between">
                                <span class="text-[#a1a1aa]">"FRAME TIME:"</span>
                                <span>{format!("{:.1} ms", t.frame_time_ms)}</span>
                            </div>
                            <div class="flex justify-between">
                                <span class="text-[#a1a1aa]">"ENTITIES:"</span>
                                <span class="text-white font-bold">{t.entity_count}</span>
                            </div>
                            <div class="flex justify-between">
                                <span class="text-[#a1a1aa]">"TRIANGLES:"</span>
                                <span class="text-white">{format!("~{triangles}")}</span>
                            </div>
                            <div class="flex justify-between">
                                <span class="text-[#a1a1aa]">"ENVIRONMENT:"</span>
                                <span class="uppercase text-[#f59e0b] font-bold">{format!("{:?}", t.time_of_day)}</span>
                            </div>
                            <div class="flex justify-between">
                                <span class="text-[#a1a1aa]">"FACILITY:"</span>
                                <span class="uppercase text-[#10b981]">{facility}</span>
                            </div>
                            <div class="flex justify-between">
                                <span class="text-[#a1a1aa]">"TIER:"</span>
                                <span class="uppercase text-[#3b82f6]">{t.quality.as_str()}</span>
                            </div>
                            <div class="flex justify-between">
                                <span class="text-[#a1a1aa]">"WORLD MODE:"</span>
                                <span class="uppercase text-white">{format!("{:?}", t.mode)}</span>
                            </div>
                            <div class="flex justify-between">
                                <span class="text-[#a1a1aa]">"POSITION:"</span>
                                <span>{format!("[{:.1}, {:.1}, {:.1}]", t.x, t.y + EYE_HEIGHT, t.z)}</span>
                            </div>
                        </div>
                    }
                }}
            </aside>
        </Show>
    }
}
