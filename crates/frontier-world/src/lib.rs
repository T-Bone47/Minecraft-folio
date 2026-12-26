pub mod app;
pub mod audio;
pub mod avatar;
pub mod bridge;
pub mod car;
pub mod circuit;
pub mod drone;
pub mod facilities;
pub mod npc;
pub mod player;
pub mod raycast;
pub mod terrain;
pub mod textures;

use bridge::{
    InboundCommand, QualityTier, WorldAppMode, is_runtime_running, push_global_command,
    set_runtime_running, strip_pending_shutdown_commands,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn mount_world(canvas_id: &str) -> Result<(), JsValue> {
    let selector = format!("#{canvas_id}");
    start_campus_world(&selector, None, JsValue::UNDEFINED)
}

#[wasm_bindgen]
pub fn start_campus_world(
    canvas_selector: &str,
    initial_quality: Option<String>,
    bridge_handle: JsValue,
) -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    let quality = QualityTier::parse(initial_quality.as_deref());

    #[cfg(target_arch = "wasm32")]
    {
        if !bridge_handle.is_undefined() && !bridge_handle.is_null() {
            bridge::wasm_bridge::set_bridge_handle(bridge_handle);
        }
        bridge::wasm_bridge::attach_webgl_context_listeners(canvas_selector);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = bridge_handle;

    if is_runtime_running() {
        strip_pending_shutdown_commands();
        push_global_command(InboundCommand::SetGameplayBlocked(false));
        push_global_command(InboundCommand::SetQuality(quality));
        push_global_command(InboundCommand::SwitchScene(WorldAppMode::Explore));
        return Ok(());
    }

    set_runtime_running(true);
    app::run_windowed_app(canvas_selector.to_string(), WorldAppMode::Explore, quality);
    Ok(())
}

#[wasm_bindgen]
pub fn start_avatar_preview(canvas_selector: &str, bridge_handle: JsValue) -> Result<(), JsValue> {
    console_error_panic_hook::set_once();

    #[cfg(target_arch = "wasm32")]
    {
        if !bridge_handle.is_undefined() && !bridge_handle.is_null() {
            bridge::wasm_bridge::set_bridge_handle(bridge_handle);
        }
        bridge::wasm_bridge::attach_webgl_context_listeners(canvas_selector);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = bridge_handle;

    if is_runtime_running() {
        strip_pending_shutdown_commands();
        push_global_command(InboundCommand::SetGameplayBlocked(false));
        push_global_command(InboundCommand::SwitchScene(WorldAppMode::AvatarPreview));
        return Ok(());
    }

    set_runtime_running(true);
    app::run_windowed_app(
        canvas_selector.to_string(),
        WorldAppMode::AvatarPreview,
        QualityTier::Medium,
    );
    Ok(())
}

#[wasm_bindgen]
pub fn dispatch_world_command(command_json: &str) -> Result<(), JsValue> {
    let cmd: InboundCommand = serde_json::from_str(command_json)
        .map_err(|err| JsValue::from_str(&format!("Invalid command JSON: {err}")))?;
    push_global_command(cmd);
    Ok(())
}

#[wasm_bindgen]
pub fn shutdown_world() {
    push_global_command(InboundCommand::Shutdown);
}
