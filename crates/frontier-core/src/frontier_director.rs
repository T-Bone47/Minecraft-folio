use crate::terrain::{depenetrate, get_terrain_surface_y};
use frontier_data::get_facility_by_id;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::LazyLock;

const EXPERIENCES_JSON: &str = include_str!("../data/director_experiences.json");
const EVIDENCE_JSON: &str = include_str!("../data/director_evidence.json");

static EXPERIENCES_CACHE: LazyLock<Vec<Value>> = LazyLock::new(|| {
    serde_json::from_str(EXPERIENCES_JSON).expect("valid embedded director_experiences.json")
});

static EVIDENCE_CACHE: LazyLock<IndexMap<String, Value>> = LazyLock::new(|| {
    serde_json::from_str(EVIDENCE_JSON).expect("valid embedded director_evidence.json")
});

pub fn get_all_experiences() -> &'static [Value] {
    &EXPERIENCES_CACHE
}

pub fn get_experience_by_id(id: &str) -> Option<&'static Value> {
    EXPERIENCES_CACHE
        .iter()
        .find(|e| e.get("id").and_then(Value::as_str) == Some(id))
}

pub fn evidence_records() -> &'static IndexMap<String, Value> {
    &EVIDENCE_CACHE
}

pub fn get_evidence_record(id: &str) -> Option<&'static Value> {
    EVIDENCE_CACHE.get(id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NavigationAction {
    EnterExploration,
    StartShowcase,
    StepShowcase,
    SkipShowcase,
    OpenEvidence,
    SwitchEvidenceLayer,
    CloseEvidence,
    FastTravel,
    ResetToSpawn,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationTransitionRequest {
    pub action: NavigationAction,
    pub experience_id: Option<String>,
    pub step_index: Option<usize>,
    pub evidence_layer: Option<String>,
    pub facility_id: Option<String>,
    pub target_position: Option<[f64; 2]>,
    pub recruiter_mode: bool,
}

impl Default for NavigationTransitionRequest {
    fn default() -> Self {
        Self {
            action: NavigationAction::EnterExploration,
            experience_id: None,
            step_index: None,
            evidence_layer: None,
            facility_id: None,
            target_position: None,
            recruiter_mode: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationState {
    pub current_mode: String,
    pub previous_mode: String,
    pub active_experience_id: Option<String>,
    pub active_step_index: usize,
    pub active_evidence_layer: String,
    pub is_inspector_open: bool,
    pub is_experience_modal_open: bool,
    pub is_recruiter_mode: bool,
    pub is_playing: bool,
    pub playback_speed: f64,
    pub last_safe_player_position: [f64; 3],
    pub transition_in_progress: bool,
}

impl Default for NavigationState {
    fn default() -> Self {
        Self {
            current_mode: "explore".to_string(),
            previous_mode: "explore".to_string(),
            active_experience_id: None,
            active_step_index: 0,
            active_evidence_layer: "problem".to_string(),
            is_inspector_open: false,
            is_experience_modal_open: false,
            is_recruiter_mode: false,
            is_playing: true,
            playback_speed: 1.0,
            last_safe_player_position: [0.0, 1.65, 0.0],
            transition_in_progress: false,
        }
    }
}

#[derive(Debug, Default)]
pub struct NavigationController {
    state: NavigationState,
}

impl NavigationController {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn state(&self) -> &NavigationState {
        &self.state
    }

    pub fn sanitize_player_coordinates(&self, x: f64, z: f64) -> [f64; 3] {
        let safe_x = if x.is_finite() { x } else { 0.0 };
        let safe_z = if z.is_finite() { z } else { 0.0 };
        let safe_2d = depenetrate(safe_x, safe_z, 0.45);
        let surface_y = get_terrain_surface_y(safe_2d.x, safe_2d.z);
        let safe_y = surface_y.max(0.0) + 1.65;
        [safe_2d.x, safe_y, safe_2d.z]
    }

    pub fn execute_transition(&mut self, req: NavigationTransitionRequest) -> bool {
        let prev = self.state.current_mode.clone();
        match req.action {
            NavigationAction::EnterExploration => {
                self.state.previous_mode = prev;
                self.state.current_mode = "explore".to_string();
                self.state.is_inspector_open = false;
                self.state.is_experience_modal_open = false;
            }
            NavigationAction::StartShowcase => {
                self.state.previous_mode = prev;
                self.state.current_mode = "showcase".to_string();
                self.state.active_experience_id = Some(
                    req.experience_id
                        .unwrap_or_else(|| "motorsport".to_string()),
                );
                self.state.active_step_index = req.step_index.unwrap_or(0);
                self.state.is_inspector_open = false;
                self.state.is_experience_modal_open = false;
                self.state.is_recruiter_mode = req.recruiter_mode;
                self.state.is_playing = true;
            }
            NavigationAction::StepShowcase => {
                if let Some(idx) = req.step_index {
                    self.state.active_step_index = idx;
                }
            }
            NavigationAction::SkipShowcase => {
                self.state.previous_mode = prev;
                self.state.current_mode = "proof".to_string();
                self.state.is_inspector_open = true;
                self.state.active_evidence_layer =
                    req.evidence_layer.unwrap_or_else(|| "problem".to_string());
            }
            NavigationAction::OpenEvidence => {
                self.state.previous_mode = prev;
                self.state.current_mode = "proof".to_string();
                self.state.is_inspector_open = true;
                if let Some(exp) = req.experience_id {
                    self.state.active_experience_id = Some(exp);
                }
                if let Some(layer) = req.evidence_layer {
                    self.state.active_evidence_layer = layer;
                }
            }
            NavigationAction::SwitchEvidenceLayer => {
                if let Some(layer) = req.evidence_layer {
                    self.state.active_evidence_layer = layer;
                }
            }
            NavigationAction::CloseEvidence => {
                self.state.is_inspector_open = false;
                self.state.current_mode = "explore".to_string();
            }
            NavigationAction::FastTravel => {
                let (mut tx, mut tz) = (0.0, 0.0);
                if let Some(fid) = req.facility_id {
                    if let Some(fac) = get_facility_by_id(&fid) {
                        tx = fac.approach_position[0];
                        tz = fac.approach_position[2];
                    }
                } else if let Some([x, z]) = req.target_position {
                    tx = x;
                    tz = z;
                }
                self.state.last_safe_player_position = self.sanitize_player_coordinates(tx, tz);
                self.state.current_mode = "explore".to_string();
                self.state.is_inspector_open = false;
                self.state.is_experience_modal_open = false;
            }
            NavigationAction::ResetToSpawn => {
                self.state.last_safe_player_position = self.sanitize_player_coordinates(0.0, 0.0);
                self.state.current_mode = "explore".to_string();
                self.state.is_inspector_open = false;
                self.state.is_experience_modal_open = false;
            }
        }
        true
    }

    pub fn set_experience_modal_open(&mut self, open: bool) {
        self.state.is_experience_modal_open = open;
    }

    pub fn set_inspector_open(&mut self, open: bool) {
        self.state.is_inspector_open = open;
        if open {
            self.state.current_mode = "proof".to_string();
        } else if self.state.current_mode == "proof" {
            self.state.current_mode = "explore".to_string();
        }
    }

    pub fn set_playback_state(&mut self, is_playing: bool, speed: Option<f64>) {
        self.state.is_playing = is_playing;
        if let Some(s) = speed
            && s.is_finite()
            && s > 0.0
        {
            self.state.playback_speed = s;
        }
    }
}
