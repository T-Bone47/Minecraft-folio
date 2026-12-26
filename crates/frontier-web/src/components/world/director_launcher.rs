use crate::components::world::bridge::WorldUiState;
use leptos::prelude::*;

#[component]
pub fn FrontierDirectorLauncher(ui: WorldUiState) -> impl IntoView {
    let visible = move || {
        !ui.show_boot.get()
            && !ui.inspector_open.get()
            && !ui.experience_modal_open.get()
            && !ui.showcase_active.get()
            && !ui.telemetry.get().drive.active
    };

    view! {
        <Show when=visible>
            <div class="fixed top-7 sm:top-3 left-1/2 -translate-x-1/2 sm:left-auto sm:right-4 sm:translate-x-0 z-[60] flex items-center gap-1.5 font-sans pointer-events-auto">
                <div class="flex items-center bg-[#171A20]/90 backdrop-blur-md border border-[#C8CDD2]/30 p-1 shadow-2xl gap-1">
                    <button
                        type="button"
                        on:click=move |_| ui.experience_modal_open.set(true)
                        class="flex items-center gap-1.5 px-2.5 sm:px-3 py-1.5 bg-[#D71D35] hover:bg-[#b01428] text-white font-mono text-[11px] sm:text-xs font-bold whitespace-nowrap transition-colors"
                        title="Open Frontier Director 2.0 Engineering Showcases (Key: P)"
                    >
                        <span>"FRONTIER DIRECTOR"</span>
                        <span class="hidden md:inline-block bg-black/30 px-1 text-[10px] font-normal text-white/90">
                            "P"
                        </span>
                    </button>
                    <button
                        type="button"
                        on:click=move |_| {
                            ui.active_experience_id.set(String::from("motorsport"));
                            ui.active_evidence_layer.set(String::from("problem"));
                            ui.inspector_open.set(true);
                        }
                        class="flex items-center gap-1 px-2.5 py-1.5 text-zinc-200 hover:text-cyan-300 font-mono text-[11px] sm:text-xs whitespace-nowrap transition-colors"
                        title="Directly inspect 6-layer engineering proof"
                    >
                        <span>"PROOF MODE"</span>
                    </button>
                </div>
            </div>
        </Show>
    }
}
