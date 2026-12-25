use crate::components::world::bridge::{InboundCommand, WorldUiState, dispatch_command};
use leptos::prelude::*;

#[component]
pub fn AudioControls(ui: WorldUiState) -> impl IntoView {
    let toggle_mute = move |_| {
        let next = !ui.audio_muted.get_untracked();
        ui.audio_muted.set(next);
        dispatch_command(InboundCommand::SetAudioMuted(next));
    };

    let on_volume = move |ev: web_sys::Event| {
        if let Ok(val) = event_target_value(&ev).parse::<f32>() {
            let clamped = val.clamp(0.0, 1.0);
            ui.audio_volume.set(clamped);
            dispatch_command(InboundCommand::SetAudioVolume(clamped));
        }
    };

    view! {
        <details class="frontier-audio pointer-events-auto">
            <summary>"Audio"</summary>
            <div class="frontier-audio-panel" style="right:12px;bottom:150px;">
                <button
                    type="button"
                    aria-pressed=move || if !ui.audio_muted.get() { "true" } else { "false" }
                    on:click=toggle_mute
                >
                    {move || if ui.audio_muted.get() { "Enable sound" } else { "Mute sound" }}
                </button>
                <label class="text-xs font-mono">
                    "Volume "
                    <input
                        aria-label="Master volume"
                        type="range"
                        min="0"
                        max="1"
                        step="0.05"
                        prop:value=move || format!("{:.2}", ui.audio_volume.get())
                        on:input=on_volume
                    />
                </label>
                <output class="text-xs font-mono">
                    {move || format!("{}%", (ui.audio_volume.get() * 100.0).round() as i32)}
                </output>
            </div>
        </details>
    }
}

#[component]
pub fn WorldAudio(ui: WorldUiState) -> impl IntoView {
    view! {
        <Show when=move || !ui.telemetry.get().drive.active>
            <div class="frontier-world-audio pointer-events-auto">
                <AudioControls ui=ui />
            </div>
        </Show>
    }
}
