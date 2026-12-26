use bevy::prelude::*;
use frontier_core::drive::{DriveState, new_drive};
use frontier_core::world_bridge::{StationPromptPayload, WorldDriveState};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QualityTier {
    High,
    #[default]
    Medium,
    Low,
    Mobile,
}

impl QualityTier {
    pub fn parse(raw: Option<&str>) -> Self {
        match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
            Some("high") => Self::High,
            Some("low") => Self::Low,
            Some("mobile") => Self::Mobile,
            Some("medium") | Some("med") | Some("auto") | None => Self::Medium,
            _ => Self::Medium,
        }
    }

    pub fn profile(self) -> QualityProfile {
        match self {
            Self::High => QualityProfile {
                tier: self,
                shadows: true,
                shadow_map_size: 1024,
                lod_distance: 80.0,
                terrain_shadow_distance: 56.0,
                clouds: true,
                fog_far: 145.0,
            },
            Self::Medium => QualityProfile {
                tier: self,
                shadows: true,
                shadow_map_size: 1024,
                lod_distance: 60.0,
                terrain_shadow_distance: 40.0,
                clouds: true,
                fog_far: 120.0,
            },
            Self::Low => QualityProfile {
                tier: self,
                shadows: false,
                shadow_map_size: 512,
                lod_distance: 44.0,
                terrain_shadow_distance: 28.0,
                clouds: false,
                fog_far: 96.0,
            },
            Self::Mobile => QualityProfile {
                tier: self,
                shadows: false,
                shadow_map_size: 512,
                lod_distance: 40.0,
                terrain_shadow_distance: 24.0,
                clouds: false,
                fog_far: 90.0,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QualityProfile {
    pub tier: QualityTier,
    pub shadows: bool,
    pub shadow_map_size: usize,
    pub lod_distance: f32,
    pub terrain_shadow_distance: f32,
    pub clouds: bool,
    pub fog_far: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PerspectiveMode {
    #[default]
    FirstPerson,
    ThirdPerson,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WorldAppMode {
    Boot,
    #[default]
    Explore,
    Inspect,
    Driving,
    DroneTour,
    AvatarPreview,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TimeOfDay {
    #[default]
    Day,
    Sunset,
    Night,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TouchInputState {
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub sprint: bool,
    pub look_x: f32,
    pub look_y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CockpitCameraConfig {
    pub fov: f32,
    pub seat_height: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "camelCase")]
pub enum InboundCommand {
    SetGameplayBlocked(bool),
    SetPerspective(PerspectiveMode),
    TogglePerspective,
    SetQuality(QualityTier),
    ReturnToSpawn,
    StartDrive,
    ResetDrive,
    ExitDrive,
    ToggleCockpit,
    SetCockpitCamera(CockpitCameraConfig),
    StartDroneTour,
    StopDroneTour,
    FlyToFacility(String),
    SetAudioMuted(bool),
    SetAudioVolume(f32),
    SetAvatarAngle(f32),
    SetReducedMotion(bool),
    SetTimeOfDay(TimeOfDay),
    SetTouchInput(TouchInputState),
    EnterExplore,
    InteractNearest,
    SwitchScene(WorldAppMode),
    Shutdown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldBridgeTelemetry {
    pub mode: WorldAppMode,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f32,
    pub pitch: f32,
    pub perspective: PerspectiveMode,
    pub quality: QualityTier,
    pub audio_muted: bool,
    pub drone_tour_active: bool,
    pub cockpit_mode: bool,
    pub avatar_angle: f32,
    pub time_of_day: TimeOfDay,
    pub fps: f32,
    pub frame_time_ms: f32,
    pub entity_count: u32,
    pub context_lost: bool,
    pub last_engine_gain: f64,
    pub last_engine_freq: f64,
    pub last_engine_cutoff: f64,
    pub station_prompt: Option<StationPromptPayload>,
    pub drive: WorldDriveState,
    pub tick: u64,
}

#[derive(Resource, Debug, Clone)]
pub struct WorldStateResource {
    pub mode: WorldAppMode,
    pub previous_mode_before_tour: WorldAppMode,
    pub player_x: f64,
    pub player_y: f64,
    pub player_z: f64,
    pub prev_player_x: f64,
    pub prev_player_y: f64,
    pub prev_player_z: f64,
    pub vel_x: f64,
    pub vel_y: f64,
    pub vel_z: f64,
    pub grounded: bool,
    pub step_distance: f64,
    pub yaw: f32,
    pub prev_yaw: f32,
    pub pitch: f32,
    pub avatar_yaw: f32,
    pub prev_avatar_yaw: f32,
    pub third_person_dist: f32,
    pub perspective: PerspectiveMode,
    pub quality: QualityTier,
    pub time_of_day: TimeOfDay,
    pub gameplay_blocked: bool,
    pub reduced_motion: bool,
    pub is_moving: bool,
    pub is_sprinting: bool,
    pub avatar_angle: f32,
    pub active_facility_id: Option<String>,
    pub inspect_target_pos: Vec3,
    pub inspect_target_look: Vec3,
    pub station_prompt: Option<StationPromptPayload>,
    pub context_lost: bool,
    pub touch: TouchInputState,
    pub pending_commands: Vec<InboundCommand>,
    pub tick: u64,
    pub fps_smooth: f32,
    pub frame_time_ms: f32,
    pub telemetry_timer: f32,
    pub last_drive_snapshot: DriveState,
}

impl Default for WorldStateResource {
    fn default() -> Self {
        Self::new(WorldAppMode::Explore, QualityTier::Medium)
    }
}

impl WorldStateResource {
    pub fn new(mode: WorldAppMode, quality: QualityTier) -> Self {
        let spawn_x = -12.0;
        let spawn_z = 7.2;
        let spawn_y = frontier_core::terrain::get_terrain_surface_y(spawn_x, spawn_z);
        Self {
            mode,
            previous_mode_before_tour: WorldAppMode::Explore,
            player_x: spawn_x,
            player_y: spawn_y,
            player_z: spawn_z,
            prev_player_x: spawn_x,
            prev_player_y: spawn_y,
            prev_player_z: spawn_z,
            vel_x: 0.0,
            vel_y: 0.0,
            vel_z: 0.0,
            grounded: true,
            step_distance: 0.0,
            yaw: 0.0,
            prev_yaw: 0.0,
            pitch: 0.0,
            avatar_yaw: std::f32::consts::PI,
            prev_avatar_yaw: std::f32::consts::PI,
            third_person_dist: 3.6,
            perspective: PerspectiveMode::FirstPerson,
            quality,
            time_of_day: TimeOfDay::Day,
            gameplay_blocked: false,
            reduced_motion: false,
            is_moving: false,
            is_sprinting: false,
            avatar_angle: 0.0,
            active_facility_id: None,
            inspect_target_pos: Vec3::new(-12.0, 3.2, 0.0),
            inspect_target_look: Vec3::new(-12.0, 1.4, -8.0),
            station_prompt: None,
            context_lost: false,
            touch: TouchInputState::default(),
            pending_commands: Vec::new(),
            tick: 0,
            fps_smooth: 60.0,
            frame_time_ms: 16.6,
            telemetry_timer: 0.0,
            last_drive_snapshot: new_drive(),
        }
    }

    pub fn snapshot_prev_player(&mut self) {
        self.prev_player_x = self.player_x;
        self.prev_player_y = self.player_y;
        self.prev_player_z = self.player_z;
        self.prev_yaw = self.yaw;
        self.prev_avatar_yaw = self.avatar_yaw;
    }

    pub fn return_to_spawn(&mut self) {
        let freed = frontier_core::terrain::depenetrate(-12.0, 4.0, 0.38);
        self.player_x = freed.x;
        self.player_z = freed.z;
        self.player_y = frontier_core::terrain::get_terrain_surface_y(freed.x, freed.z);
        self.vel_x = 0.0;
        self.vel_y = 0.0;
        self.vel_z = 0.0;
        self.grounded = true;
        self.yaw = 0.0;
        self.pitch = 0.0;
        self.avatar_yaw = std::f32::consts::PI;
        self.snapshot_prev_player();
        self.mode = WorldAppMode::Explore;
    }

    pub fn snapshot(
        &self,
        drive_active: bool,
        drive_state: &DriveState,
        cockpit_mode: bool,
        audio: &crate::audio::AudioTargetState,
        entity_count: u32,
    ) -> WorldBridgeTelemetry {
        WorldBridgeTelemetry {
            mode: self.mode,
            x: self.player_x,
            y: self.player_y,
            z: self.player_z,
            yaw: self.yaw,
            pitch: self.pitch,
            perspective: self.perspective,
            quality: self.quality,
            audio_muted: audio.muted,
            drone_tour_active: self.mode == WorldAppMode::DroneTour,
            cockpit_mode,
            avatar_angle: self.avatar_angle,
            time_of_day: self.time_of_day,
            fps: self.fps_smooth,
            frame_time_ms: self.frame_time_ms,
            entity_count,
            context_lost: self.context_lost,
            last_engine_gain: audio.effective_engine_gain(),
            last_engine_freq: audio.drive_frequency,
            last_engine_cutoff: audio.drive_cutoff,
            station_prompt: self.station_prompt.clone(),
            drive: WorldDriveState::from_drive_state(drive_state, drive_active),
            tick: self.tick,
        }
    }
}

#[derive(Default)]
pub struct SharedCommandQueue {
    pub commands: Vec<InboundCommand>,
    pub context_lost: bool,
    pub runtime_running: bool,
}

pub fn global_command_queue() -> &'static Arc<Mutex<SharedCommandQueue>> {
    static QUEUE: OnceLock<Arc<Mutex<SharedCommandQueue>>> = OnceLock::new();
    QUEUE.get_or_init(|| Arc::new(Mutex::new(SharedCommandQueue::default())))
}

pub fn push_global_command(cmd: InboundCommand) {
    if let Ok(mut queue) = global_command_queue().lock() {
        queue.commands.push(cmd);
    }
}

/// Drops any queued `Shutdown` commands so a route re-entry `SwitchScene`
/// in the same frame cannot tear down newly attached canvas listeners.
pub fn strip_pending_shutdown_commands() {
    if let Ok(mut queue) = global_command_queue().lock() {
        queue
            .commands
            .retain(|c| !matches!(c, InboundCommand::Shutdown));
    }
}

pub fn take_global_commands() -> (Vec<InboundCommand>, bool) {
    if let Ok(mut queue) = global_command_queue().lock() {
        let cmds = std::mem::take(&mut queue.commands);
        return (cmds, queue.context_lost);
    }
    (Vec::new(), false)
}

pub fn set_runtime_running(running: bool) {
    if let Ok(mut queue) = global_command_queue().lock() {
        queue.runtime_running = running;
        if !running {
            queue.context_lost = false;
        }
    }
}

pub fn is_runtime_running() -> bool {
    global_command_queue()
        .lock()
        .map(|q| q.runtime_running)
        .unwrap_or(false)
}

#[cfg(target_arch = "wasm32")]
pub mod wasm_bridge {
    use super::*;
    use frontier_core::drive::DriveInput;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::prelude::*;

    struct CanvasListeners {
        element: web_sys::Element,
        document: web_sys::Document,
        on_lost: Closure<dyn FnMut(web_sys::Event)>,
        on_restored: Closure<dyn FnMut(web_sys::Event)>,
        on_click: Closure<dyn FnMut(web_sys::MouseEvent)>,
        on_pl_change: Closure<dyn FnMut(web_sys::Event)>,
    }

    std::thread_local! {
        static BRIDGE_HANDLE: std::cell::RefCell<Option<JsValue>> =
            const { std::cell::RefCell::new(None) };
        static CANVAS_LISTENERS: std::cell::RefCell<Option<CanvasListeners>> =
            const { std::cell::RefCell::new(None) };
        static POINTER_LOCKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        static POINTER_LOCK_ALLOWED: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    }

    pub fn set_bridge_handle(handle: JsValue) {
        if handle.is_undefined() || handle.is_null() {
            return;
        }
        BRIDGE_HANDLE.with(|slot| {
            *slot.borrow_mut() = Some(handle);
        });
    }

    pub fn is_pointer_locked() -> bool {
        POINTER_LOCKED.with(|c| c.get())
    }

    pub fn set_pointer_lock_allowed(allowed: bool) {
        POINTER_LOCK_ALLOWED.with(|c| c.set(allowed));
    }

    pub fn exit_pointer_lock() {
        POINTER_LOCKED.with(|c| c.set(false));
        if let Some(window) = web_sys::window()
            && let Some(document) = window.document()
            && document.pointer_lock_element().is_some()
        {
            document.exit_pointer_lock();
        }
    }

    pub fn detach_webgl_context_listeners() {
        exit_pointer_lock();
        CANVAS_LISTENERS.with(|slot| {
            if let Some(old) = slot.borrow_mut().take() {
                let _ = old.element.remove_event_listener_with_callback(
                    "webglcontextlost",
                    old.on_lost.as_ref().unchecked_ref(),
                );
                let _ = old.element.remove_event_listener_with_callback(
                    "webglcontextrestored",
                    old.on_restored.as_ref().unchecked_ref(),
                );
                let _ = old.element.remove_event_listener_with_callback(
                    "click",
                    old.on_click.as_ref().unchecked_ref(),
                );
                let _ = old.document.remove_event_listener_with_callback(
                    "pointerlockchange",
                    old.on_pl_change.as_ref().unchecked_ref(),
                );
            }
        });
        if let Ok(mut queue) = global_command_queue().lock() {
            queue.context_lost = false;
        }
    }

    fn call_handle_method(method: &str, arg: &JsValue) {
        BRIDGE_HANDLE.with(|slot| {
            let Some(handle) = slot.borrow().clone() else {
                return;
            };
            if let Ok(prop) = js_sys::Reflect::get(&handle, &JsValue::from_str(method))
                && let Ok(func) = prop.dyn_into::<js_sys::Function>()
            {
                let _ = func.call1(&handle, arg);
            }
        });
    }

    pub fn emit_telemetry(telemetry: &WorldBridgeTelemetry) {
        if let Ok(json) = serde_json::to_string(telemetry)
            && let Ok(js_val) = js_sys::JSON::parse(&json)
        {
            call_handle_method("onTelemetry", &js_val);
        }
    }

    pub fn emit_interact(payload: &StationPromptPayload) {
        if let Ok(json) = serde_json::to_string(payload)
            && let Ok(js_val) = js_sys::JSON::parse(&json)
        {
            call_handle_method("onInteract", &js_val);
        }
    }

    pub fn emit_lap_complete(state: &DriveState, sample_count: usize) {
        let summary = serde_json::json!({
            "completed": state.completed,
            "time": state.time,
            "sectors": state.sectors,
            "collisions": state.collisions,
            "sampleCount": sample_count,
        });
        if let Ok(js_val) = js_sys::JSON::parse(&summary.to_string()) {
            call_handle_method("onLapComplete", &js_val);
        }
    }

    pub fn emit_context_lost() {
        call_handle_method("onContextLost", &JsValue::NULL);
    }

    pub fn emit_context_restored() {
        call_handle_method("onContextRestored", &JsValue::NULL);
    }

    pub fn attach_webgl_context_listeners(canvas_selector: &str) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(document) = window.document() else {
            return;
        };
        let Ok(Some(el)) = document.query_selector(canvas_selector) else {
            return;
        };

        let same_el = CANVAS_LISTENERS.with(|slot| {
            slot.borrow()
                .as_ref()
                .is_some_and(|existing| existing.element == el)
        });
        if same_el {
            return;
        }
        detach_webgl_context_listeners();

        let on_lost = Closure::<dyn FnMut(web_sys::Event)>::new(move |ev: web_sys::Event| {
            ev.prevent_default();
            if let Ok(mut queue) = global_command_queue().lock() {
                queue.context_lost = true;
            }
            emit_context_lost();
        });
        let on_restored = Closure::<dyn FnMut(web_sys::Event)>::new(move |_ev: web_sys::Event| {
            if let Ok(mut queue) = global_command_queue().lock() {
                queue.context_lost = false;
            }
            emit_context_restored();
        });
        let click_el = el.clone();
        let on_click =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |_ev: web_sys::MouseEvent| {
                let allowed = POINTER_LOCK_ALLOWED.with(|c| c.get());
                let locked = POINTER_LOCKED.with(|c| c.get());
                if allowed && !locked {
                    click_el.request_pointer_lock();
                }
            });
        let pl_doc = document.clone();
        let pl_el = el.clone();
        let on_pl_change = Closure::<dyn FnMut(web_sys::Event)>::new(move |_ev: web_sys::Event| {
            let is_locked = pl_doc
                .pointer_lock_element()
                .is_some_and(|active| active == pl_el);
            POINTER_LOCKED.with(|c| c.set(is_locked));
        });

        let _ = el
            .add_event_listener_with_callback("webglcontextlost", on_lost.as_ref().unchecked_ref());
        let _ = el.add_event_listener_with_callback(
            "webglcontextrestored",
            on_restored.as_ref().unchecked_ref(),
        );
        let _ = el.add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref());
        let _ = document.add_event_listener_with_callback(
            "pointerlockchange",
            on_pl_change.as_ref().unchecked_ref(),
        );
        CANVAS_LISTENERS.with(|slot| {
            *slot.borrow_mut() = Some(CanvasListeners {
                element: el,
                document,
                on_lost,
                on_restored,
                on_click,
                on_pl_change,
            });
        });
    }

    pub fn mirror_drive_state(state: &DriveState) {
        let Some(window) = web_sys::window() else {
            return;
        };
        if let Ok(json) = serde_json::to_string(state)
            && let Ok(js_val) = js_sys::JSON::parse(&json)
        {
            let _ =
                js_sys::Reflect::set(&window, &JsValue::from_str("__frontierDriveState"), &js_val);
        }
    }

    pub fn poll_lap_driver(state: &DriveState, fallback: DriveInput) -> DriveInput {
        let Some(window) = web_sys::window() else {
            return fallback;
        };
        let Ok(prop) = js_sys::Reflect::get(&window, &JsValue::from_str("__frontierLapDriver"))
        else {
            return fallback;
        };
        let Ok(func) = prop.dyn_into::<js_sys::Function>() else {
            return fallback;
        };
        let (Ok(sim_json), Ok(kb_json)) = (
            serde_json::to_string(state),
            serde_json::to_string(&fallback),
        ) else {
            return fallback;
        };
        let (Ok(sim_js), Ok(kb_js)) = (
            js_sys::JSON::parse(&sim_json),
            js_sys::JSON::parse(&kb_json),
        ) else {
            return fallback;
        };
        let Ok(out) = func.call2(&window, &sim_js, &kb_js) else {
            return fallback;
        };
        let Ok(out_str) = js_sys::JSON::stringify(&out) else {
            return fallback;
        };
        let Some(text) = out_str.as_string() else {
            return fallback;
        };
        serde_json::from_str::<DriveInput>(&text).unwrap_or(fallback)
    }

    pub fn load_player_session() -> Option<(f64, f64, f64, f32, f32)> {
        let window = web_sys::window()?;
        let storage = window.session_storage().ok().flatten()?;
        let raw = storage
            .get_item("asish_world_player_state")
            .ok()
            .flatten()?;
        let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
        let x = val.get("x")?.as_f64()?;
        let y = val.get("y").and_then(|v| v.as_f64()).unwrap_or(0.5);
        let z = val.get("z")?.as_f64()?;
        let yaw = val.get("yaw").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        let pitch = val.get("pitch").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        if x.is_finite() && y.is_finite() && z.is_finite() {
            Some((x, y, z, yaw, pitch))
        } else {
            None
        }
    }

    pub fn save_player_session(x: f64, y: f64, z: f64, yaw: f32, pitch: f32) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Ok(Some(storage)) = window.session_storage() else {
            return;
        };
        let payload = serde_json::json!({
            "x": x,
            "y": y,
            "z": z,
            "yaw": yaw,
            "pitch": pitch,
        });
        let _ = storage.set_item("asish_world_player_state", &payload.to_string());
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub mod wasm_bridge {
    use super::*;
    use frontier_core::drive::DriveInput;

    pub fn is_pointer_locked() -> bool {
        false
    }
    pub fn set_pointer_lock_allowed(_allowed: bool) {}
    pub fn exit_pointer_lock() {}
    pub fn detach_webgl_context_listeners() {}
    pub fn emit_telemetry(_telemetry: &WorldBridgeTelemetry) {}
    pub fn emit_interact(_payload: &StationPromptPayload) {}
    pub fn emit_lap_complete(_state: &DriveState, _sample_count: usize) {}
    pub fn mirror_drive_state(_state: &DriveState) {}
    pub fn poll_lap_driver(_state: &DriveState, fallback: DriveInput) -> DriveInput {
        fallback
    }
    pub fn load_player_session() -> Option<(f64, f64, f64, f32, f32)> {
        None
    }
    pub fn save_player_session(_x: f64, _y: f64, _z: f64, _yaw: f32, _pitch: f32) {}
}
