use crate::state::{AppState, SafeStorage, TimeOfDay as AppTimeOfDay};
use frontier_core::digital_twin::{LapRecord, create_lap_record};
use frontier_core::drive::{DriveState, TelemetrySample, generate_reference, new_drive};
use frontier_core::visitor::{JourneyId, TourLength};
use frontier_core::world_bridge::{StationPromptPayload, WorldDriveState};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const INTRO_SEEN_KEY: &str = "asish_world_intro_seen";
pub const EYE_HEIGHT: f64 = 1.65;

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
    pub fn as_str(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
            Self::Mobile => "mobile",
        }
    }

    pub fn parse(raw: Option<&str>) -> Self {
        match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
            Some("high") => Self::High,
            Some("low") => Self::Low,
            Some("mobile") => Self::Mobile,
            _ => Self::Medium,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PerspectiveMode {
    #[default]
    FirstPerson,
    ThirdPerson,
}

impl PerspectiveMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::FirstPerson => "FIRST-PERSON",
            Self::ThirdPerson => "THIRD-PERSON",
        }
    }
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

impl From<AppTimeOfDay> for TimeOfDay {
    fn from(value: AppTimeOfDay) -> Self {
        match value {
            AppTimeOfDay::Day => Self::Day,
            AppTimeOfDay::Sunset => Self::Sunset,
            AppTimeOfDay::Night => Self::Night,
        }
    }
}

impl From<TimeOfDay> for AppTimeOfDay {
    fn from(value: TimeOfDay) -> Self {
        match value {
            TimeOfDay::Day => Self::Day,
            TimeOfDay::Sunset => Self::Sunset,
            TimeOfDay::Night => Self::Night,
        }
    }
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

impl Default for WorldBridgeTelemetry {
    fn default() -> Self {
        Self {
            mode: WorldAppMode::Explore,
            x: -12.0,
            y: 0.5,
            z: 7.2,
            yaw: 0.0,
            pitch: 0.0,
            perspective: PerspectiveMode::FirstPerson,
            quality: QualityTier::Medium,
            audio_muted: true,
            drone_tour_active: false,
            cockpit_mode: false,
            avatar_angle: 0.0,
            time_of_day: TimeOfDay::Day,
            fps: 60.0,
            frame_time_ms: 16.6,
            entity_count: 0,
            context_lost: false,
            last_engine_gain: 0.0,
            last_engine_freq: 65.0,
            last_engine_cutoff: 300.0,
            station_prompt: None,
            drive: WorldDriveState::from_drive_state(&new_drive(), false),
            tick: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WorldQueryParams {
    pub quality: QualityTier,
    pub experience: Option<String>,
    pub mode: Option<String>,
    pub layer: Option<String>,
    pub roleforge: bool,
    pub preset: Option<String>,
}

impl WorldQueryParams {
    pub fn parse(search: &str) -> Self {
        let trimmed = search.trim_start_matches('?');
        let mut map = BTreeMap::new();
        for pair in trimmed.split('&') {
            if pair.is_empty() {
                continue;
            }
            let mut parts = pair.splitn(2, '=');
            if let Some(k) = parts.next() {
                let v = parts.next().unwrap_or("");
                map.insert(k.to_ascii_lowercase(), v.to_string());
            }
        }
        let quality = QualityTier::parse(map.get("quality").map(String::as_str));
        let experience = map.get("experience").filter(|s| !s.is_empty()).cloned();
        let mode = map.get("mode").filter(|s| !s.is_empty()).cloned();
        let layer = map.get("layer").filter(|s| !s.is_empty()).cloned();
        let roleforge = matches!(
            map.get("roleforge")
                .map(|s| s.to_ascii_lowercase())
                .as_deref(),
            Some("1") | Some("true") | Some("open") | Some("yes")
        );
        let preset = map.get("preset").filter(|s| !s.is_empty()).cloned();
        Self {
            quality,
            experience,
            mode,
            layer,
            roleforge,
            preset,
        }
    }

    pub fn from_browser_location() -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            let search = web_sys::window()
                .and_then(|w| w.location().search().ok())
                .unwrap_or_default();
            Self::parse(&search)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            Self::default()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VisitorTourStatus {
    #[default]
    Idle,
    Active,
    Paused,
    Completed,
}

#[derive(Clone, Copy)]
pub struct WorldUiState {
    pub show_boot: RwSignal<bool>,
    pub boot_dirt_mode: RwSignal<bool>,
    pub context_lost: RwSignal<bool>,
    pub mount_status: RwSignal<String>,
    pub telemetry: RwSignal<WorldBridgeTelemetry>,
    pub quality: RwSignal<QualityTier>,
    pub active_slot: RwSignal<usize>,
    pub active_facility_id: RwSignal<Option<String>>,
    pub active_station_modal: RwSignal<Option<String>>,
    pub audio_muted: RwSignal<bool>,
    pub audio_volume: RwSignal<f32>,
    pub touch_state: RwSignal<TouchInputState>,
    pub is_coarse_pointer: RwSignal<bool>,
    pub reduced_motion: RwSignal<bool>,

    // Director 2.0
    pub experience_modal_open: RwSignal<bool>,
    pub inspector_open: RwSignal<bool>,
    pub showcase_active: RwSignal<bool>,
    pub showcase_step: RwSignal<usize>,
    pub showcase_playing: RwSignal<bool>,
    pub showcase_speed: RwSignal<f32>,
    pub showcase_recruiter_fast: RwSignal<bool>,
    pub showcase_elapsed_s: RwSignal<f32>,
    pub active_experience_id: RwSignal<String>,
    pub active_evidence_layer: RwSignal<String>,
    pub preset_name: RwSignal<Option<String>>,

    // Secondary HUD modals
    pub profile_modal_open: RwSignal<bool>,
    pub advancements_open: RwSignal<bool>,
    pub command_palette_open: RwSignal<bool>,
    pub deep_dive_open: RwSignal<bool>,
    pub recruiter_walkthrough_open: RwSignal<bool>,
    pub roleforge_modal_open: RwSignal<bool>,
    pub defense_modal_open: RwSignal<bool>,
    pub xray_modal_open: RwSignal<bool>,
    pub multiverse_modal_open: RwSignal<bool>,

    // Cockpit customization
    pub cockpit_fov: RwSignal<f32>,
    pub cockpit_seat: RwSignal<f32>,

    // Missions & Digital Twin replay
    pub mission_step: RwSignal<String>,
    pub mission_drive_status: RwSignal<String>,
    pub mission_experiment_status: RwSignal<String>,
    pub mission_system_status: RwSignal<String>,
    pub recorded_samples: RwSignal<Vec<TelemetrySample>>,
    pub active_lap: RwSignal<Option<LapRecord>>,

    // Visitor tours in-world
    pub visitor_journey: RwSignal<JourneyId>,
    pub visitor_length: RwSignal<TourLength>,
    pub visitor_status: RwSignal<VisitorTourStatus>,
    pub visitor_index: RwSignal<usize>,
}

impl WorldUiState {
    pub fn new(params: WorldQueryParams) -> Self {
        let intro_seen = SafeStorage::session()
            .get_item(INTRO_SEEN_KEY)
            .is_some_and(|v| v == "true");

        let is_deep_link_director =
            matches!(params.mode.as_deref(), Some("showcase") | Some("proof"));
        let initial_boot = !intro_seen && !is_deep_link_director && !params.roleforge;
        let exp_id = params
            .experience
            .clone()
            .unwrap_or_else(|| "motorsport".to_string());
        let layer_id = normalize_layer_id(params.layer.as_deref()).to_string();
        let showcase_active = params.mode.as_deref() == Some("showcase");
        let inspector_open = params.mode.as_deref() == Some("proof");
        let experience_modal_open =
            params.experience.is_some() && params.mode.is_none() && !params.roleforge;

        let initial_telemetry = WorldBridgeTelemetry {
            quality: params.quality,
            ..Default::default()
        };

        Self {
            show_boot: RwSignal::new(initial_boot),
            boot_dirt_mode: RwSignal::new(false),
            context_lost: RwSignal::new(false),
            mount_status: RwSignal::new(String::from("INITIALIZING BEVY WEBGL2 WORLD...")),
            telemetry: RwSignal::new(initial_telemetry),
            quality: RwSignal::new(params.quality),
            active_slot: RwSignal::new(0),
            active_facility_id: RwSignal::new(None),
            active_station_modal: RwSignal::new(None),
            audio_muted: RwSignal::new(true),
            audio_volume: RwSignal::new(0.45),
            touch_state: RwSignal::new(TouchInputState::default()),
            is_coarse_pointer: RwSignal::new(false),
            reduced_motion: RwSignal::new(false),
            experience_modal_open: RwSignal::new(experience_modal_open),
            inspector_open: RwSignal::new(inspector_open),
            showcase_active: RwSignal::new(showcase_active),
            showcase_step: RwSignal::new(0),
            showcase_playing: RwSignal::new(showcase_active),
            showcase_speed: RwSignal::new(1.0),
            showcase_recruiter_fast: RwSignal::new(true),
            showcase_elapsed_s: RwSignal::new(0.0),
            active_experience_id: RwSignal::new(exp_id),
            active_evidence_layer: RwSignal::new(layer_id),
            preset_name: RwSignal::new(params.preset),
            profile_modal_open: RwSignal::new(false),
            advancements_open: RwSignal::new(false),
            command_palette_open: RwSignal::new(false),
            deep_dive_open: RwSignal::new(false),
            recruiter_walkthrough_open: RwSignal::new(false),
            roleforge_modal_open: RwSignal::new(params.roleforge),
            defense_modal_open: RwSignal::new(false),
            xray_modal_open: RwSignal::new(false),
            multiverse_modal_open: RwSignal::new(false),
            cockpit_fov: RwSignal::new(68.0),
            cockpit_seat: RwSignal::new(0.0),
            mission_step: RwSignal::new(String::from("DRIVE_OR_LOAD")),
            mission_drive_status: RwSignal::new(String::from("not started")),
            mission_experiment_status: RwSignal::new(String::from("not started")),
            mission_system_status: RwSignal::new(String::from("not started")),
            recorded_samples: RwSignal::new(Vec::new()),
            active_lap: RwSignal::new(None),
            visitor_journey: RwSignal::new(JourneyId::Recruiter),
            visitor_length: RwSignal::new(TourLength::Short),
            visitor_status: RwSignal::new(VisitorTourStatus::Idle),
            visitor_index: RwSignal::new(0),
        }
    }

    pub fn is_gameplay_blocked_tracked(&self, app_state: &AppState) -> bool {
        self.show_boot.get()
            || self.context_lost.get()
            || self.showcase_active.get()
            || app_state.cli_open.get()
            || app_state.minimap_open.get()
            || app_state.directory_open.get()
            || self.active_station_modal.get().is_some()
            || self.experience_modal_open.get()
            || self.inspector_open.get()
            || self.profile_modal_open.get()
            || self.advancements_open.get()
            || self.command_palette_open.get()
            || self.deep_dive_open.get()
            || self.recruiter_walkthrough_open.get()
            || self.roleforge_modal_open.get()
            || self.defense_modal_open.get()
            || self.xray_modal_open.get()
            || self.multiverse_modal_open.get()
    }

    pub fn is_gameplay_blocked_untracked(&self, app_state: &AppState) -> bool {
        self.show_boot.get_untracked()
            || self.context_lost.get_untracked()
            || self.showcase_active.get_untracked()
            || app_state.cli_open.get_untracked()
            || app_state.minimap_open.get_untracked()
            || app_state.directory_open.get_untracked()
            || self.active_station_modal.get_untracked().is_some()
            || self.experience_modal_open.get_untracked()
            || self.inspector_open.get_untracked()
            || self.profile_modal_open.get_untracked()
            || self.advancements_open.get_untracked()
            || self.command_palette_open.get_untracked()
            || self.deep_dive_open.get_untracked()
            || self.recruiter_walkthrough_open.get_untracked()
            || self.roleforge_modal_open.get_untracked()
            || self.defense_modal_open.get_untracked()
            || self.xray_modal_open.get_untracked()
            || self.multiverse_modal_open.get_untracked()
    }

    /// Closes strictly one topmost overlay per Escape press.
    pub fn close_top_overlay(&self, app_state: &AppState) -> bool {
        if self.inspector_open.get_untracked() {
            self.inspector_open.set(false);
            return true;
        }
        if self.experience_modal_open.get_untracked() {
            self.experience_modal_open.set(false);
            return true;
        }
        if self.active_station_modal.get_untracked().is_some() {
            self.active_station_modal.set(None);
            return true;
        }
        if self.profile_modal_open.get_untracked() {
            self.profile_modal_open.set(false);
            return true;
        }
        if app_state.directory_open.get_untracked() {
            app_state.directory_open.set(false);
            return true;
        }
        if self.command_palette_open.get_untracked() {
            self.command_palette_open.set(false);
            return true;
        }
        if self.advancements_open.get_untracked() {
            self.advancements_open.set(false);
            return true;
        }
        if self.recruiter_walkthrough_open.get_untracked() {
            self.recruiter_walkthrough_open.set(false);
            return true;
        }
        if self.deep_dive_open.get_untracked() {
            self.deep_dive_open.set(false);
            return true;
        }
        if self.roleforge_modal_open.get_untracked() {
            self.roleforge_modal_open.set(false);
            return true;
        }
        if self.defense_modal_open.get_untracked() {
            self.defense_modal_open.set(false);
            return true;
        }
        if self.xray_modal_open.get_untracked() {
            self.xray_modal_open.set(false);
            return true;
        }
        if self.multiverse_modal_open.get_untracked() {
            self.multiverse_modal_open.set(false);
            return true;
        }
        if app_state.minimap_open.get_untracked() {
            app_state.minimap_open.set(false);
            return true;
        }
        if self.showcase_active.get_untracked() {
            self.showcase_active.set(false);
            self.showcase_playing.set(false);
            dispatch_command(InboundCommand::EnterExplore);
            return true;
        }
        false
    }

    pub fn load_bundled_reference_lap(&self) {
        let reference = generate_reference();
        let record = create_lap_record(
            &reference.state,
            &reference.samples,
            reference.source,
            None,
            None,
        );
        self.active_lap.set(Some(record));
        self.mission_drive_status.set(String::from("in progress"));
    }

    pub fn record_telemetry_snapshot(&self, snap: WorldBridgeTelemetry) {
        if snap.drive.active {
            let sample = TelemetrySample {
                timestamp: snap.drive.lap_time_s,
                yaw: snap.drive.yaw,
                x: snap.drive.x,
                z: snap.drive.z,
                speed: snap.drive.speed_mps,
                acceleration: 0.0,
                throttle: snap.drive.throttle,
                brake: snap.drive.brake,
                steering: snap.drive.steering,
                lap_progress: snap.drive.lap_progress,
                distance: snap.drive.lap_progress * 2.0 * std::f64::consts::PI * 45.0,
                sector: snap.drive.sector,
                lap_time: snap.drive.lap_time_s,
                valid: snap.drive.valid,
            };
            self.recorded_samples.update(|list| {
                if list.is_empty() && snap.drive.lap_time_s < 0.25 {
                    list.push(sample);
                } else if list
                    .last()
                    .is_some_and(|prev| snap.drive.lap_time_s < prev.timestamp)
                {
                    list.clear();
                    list.push(sample);
                } else if list.len() < 6000 {
                    list.push(sample);
                }
            });
        }
        if snap.context_lost {
            let _ = self.context_lost.try_set(true);
        }
        let _ = self.telemetry.try_set(snap);
    }

    pub fn record_lap_complete(&self, time_s: f64, sectors: Vec<f64>, collisions: u32) {
        let mut samples = self.recorded_samples.get_untracked();
        let source = if samples.len() >= 4 {
            frontier_core::drive::LapSource::Visitor
        } else {
            samples = generate_reference().samples;
            frontier_core::drive::LapSource::Reference
        };
        let state = DriveState {
            throttle: 0.0,
            brake: 0.0,
            x: -45.0,
            z: 0.0,
            yaw: 0.0,
            speed: 0.0,
            steering: 0.0,
            time: time_s,
            progress: std::f64::consts::TAU,
            next_gate: 4,
            sectors,
            gate_time: time_s,
            completed: true,
            collisions,
            wall_contact: collisions > 0,
        };
        let record = create_lap_record(&state, &samples, source, None, None);
        self.active_lap.set(Some(record));
        self.recorded_samples.set(Vec::new());
        self.mission_drive_status.set(String::from("in progress"));
        self.active_station_modal
            .set(Some(String::from("drive_debrief")));
    }

    pub fn enter_world(&self) {
        let _ = SafeStorage::session().set_item(INTRO_SEEN_KEY, "true");
        self.show_boot.set(false);
        dispatch_command(InboundCommand::SetGameplayBlocked(false));
        dispatch_command(InboundCommand::EnterExplore);
        focus_world_canvas();
    }
}

pub fn normalize_layer_id(raw: Option<&str>) -> &'static str {
    match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("architecture") => "architecture",
        Some("algorithm") => "algorithm",
        Some("evidence") => "evidence",
        Some("tradeoffs") => "tradeoffs",
        Some("source") => "source",
        _ => "problem",
    }
}

pub fn map_facility_to_station_id(facility_id: &str) -> &'static str {
    match facility_id {
        "garage" => "f1_car_inspect",
        "telemetry" => "pipeline_observatory",
        "simulation" => "lap_simulator",
        "operations" => "race_strategy",
        "aiml" => "ml_playground",
        "hq" => "hq_profile",
        "collaboration" => "visitor_center",
        _ => "f1_car_inspect",
    }
}

pub fn dispatch_command(cmd: InboundCommand) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Ok(json) = serde_json::to_string(&cmd) {
            js_interop::dispatch_world_command_js(&json);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = cmd;
}

pub fn exit_pointer_lock_if_active() {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(doc) = web_sys::window().and_then(|w| w.document())
            && doc.pointer_lock_element().is_some()
        {
            doc.exit_pointer_lock();
        }
    }
}

pub fn focus_world_canvas() {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        if let Some(canvas) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("frontier-world-canvas"))
            .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = canvas.focus();
        }
    }
}

pub fn is_webgl2_available() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        js_interop::probe_webgl2()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}

pub fn detect_coarse_pointer() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.match_media("(pointer: coarse)").ok().flatten())
            .is_some_and(|mql| mql.matches())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

pub fn detect_reduced_motion() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| {
                w.match_media("(prefers-reduced-motion: reduce)")
                    .ok()
                    .flatten()
            })
            .is_some_and(|mql| mql.matches())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

#[cfg(target_arch = "wasm32")]
pub mod js_interop {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = "let cachedLoader = null;
export async function loadAndStartCampus(canvasId, quality, handle) {
  cachedLoader = await import('/static-bridge/world-loader.js');
  return await cachedLoader.startCampusWorld(canvasId, quality, handle);
}
export async function loadAndStartAvatar(canvasId, handle) {
  cachedLoader = await import('/static-bridge/world-loader.js');
  return await cachedLoader.startAvatarPreview(canvasId, handle);
}
export function dispatch_world_command_js(json) {
  if (cachedLoader && typeof cachedLoader.dispatchWorldCommand === 'function') {
    cachedLoader.dispatchWorldCommand(json);
  }
}
export function park_world_canvas_js() {
  if (cachedLoader && typeof cachedLoader.parkFrontierWorld === 'function') {
    cachedLoader.parkFrontierWorld();
  } else if (typeof window.__frontierParkWorldCanvas === 'function') {
    window.__frontierParkWorldCanvas();
  }
}
export function probe_webgl2() {
  try {
    const c = document.createElement('canvas');
    const gl = c.getContext('webgl2');
    if (!gl) return false;
    const ext = gl.getExtension('WEBGL_lose_context');
    if (ext && typeof ext.loseContext === 'function') ext.loseContext();
    return true;
  } catch {
    return false;
  }
}")]
    extern "C" {
        #[wasm_bindgen(catch)]
        pub async fn loadAndStartCampus(
            canvas_id: &str,
            quality: &str,
            handle: &JsValue,
        ) -> Result<JsValue, JsValue>;

        #[wasm_bindgen(catch)]
        pub async fn loadAndStartAvatar(
            canvas_id: &str,
            handle: &JsValue,
        ) -> Result<JsValue, JsValue>;

        pub fn dispatch_world_command_js(json: &str);
        pub fn park_world_canvas_js();
        pub fn probe_webgl2() -> bool;
    }
}
