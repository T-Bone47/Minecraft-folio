use crate::drive::DriveState;
use frontier_data::facilities::{FACILITIES, FacilityLocation, get_facility_by_id};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActiveFacilityKind {
    Garage,
    Telemetry,
    Simulation,
    Operations,
    #[serde(rename = "aiml")]
    AiMl,
    Hq,
    Collaboration,
}

impl ActiveFacilityKind {
    pub fn as_id(self) -> &'static str {
        match self {
            Self::Garage => "garage",
            Self::Telemetry => "telemetry",
            Self::Simulation => "simulation",
            Self::Operations => "operations",
            Self::AiMl => "aiml",
            Self::Hq => "hq",
            Self::Collaboration => "collaboration",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "garage" => Some(Self::Garage),
            "telemetry" => Some(Self::Telemetry),
            "simulation" => Some(Self::Simulation),
            "operations" => Some(Self::Operations),
            "aiml" => Some(Self::AiMl),
            "hq" => Some(Self::Hq),
            "collaboration" => Some(Self::Collaboration),
            _ => None,
        }
    }

    pub fn facility(self) -> &'static FacilityLocation {
        get_facility_by_id(self.as_id()).unwrap_or(&FACILITIES[0])
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldDriveState {
    pub active: bool,
    pub speed_mps: f64,
    pub speed_kmh: f64,
    pub throttle: f64,
    pub brake: f64,
    pub steering: f64,
    pub yaw: f64,
    pub x: f64,
    pub z: f64,
    pub lap_progress: f64,
    pub lap_time_s: f64,
    pub sector: u8,
    pub collisions: u32,
    pub completed: bool,
    pub wall_contact: bool,
    pub valid: bool,
}

impl WorldDriveState {
    pub fn from_drive_state(state: &DriveState, active: bool) -> Self {
        let lap_progress = (state.progress / (std::f64::consts::PI * 2.0)).clamp(0.0, 1.0);
        Self {
            active,
            speed_mps: state.speed,
            speed_kmh: state.speed.abs() * 3.6,
            throttle: state.throttle,
            brake: state.brake,
            steering: state.steering,
            yaw: state.yaw,
            x: state.x,
            z: state.z,
            lap_progress,
            lap_time_s: state.time,
            sector: state.next_gate.min(4),
            collisions: state.collisions,
            completed: state.completed,
            wall_contact: state.wall_contact,
            valid: state.collisions == 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldTelemetrySnapshot {
    pub timestamp_s: f64,
    pub drive: WorldDriveState,
    pub ghost_delta_s: Option<f64>,
    pub ghost_delta_formatted: Option<String>,
    pub is_ahead_of_ghost: Option<bool>,
    pub active_facility: Option<ActiveFacilityKind>,
    pub sample_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StationPromptPayload {
    pub facility: ActiveFacilityKind,
    pub facility_id: String,
    pub facility_name: String,
    pub code: String,
    pub tagline: String,
    pub project_slug: Option<String>,
    pub distance_m: f64,
    pub in_range: bool,
    pub prompt_label: String,
}

impl StationPromptPayload {
    pub fn from_facility(kind: ActiveFacilityKind, distance_m: f64, in_range: bool) -> Self {
        let fac = kind.facility();
        Self {
            facility: kind,
            facility_id: fac.id.clone(),
            facility_name: fac.name.clone(),
            code: fac.code.clone(),
            tagline: fac.tagline.clone(),
            project_slug: fac.project_slug.clone(),
            distance_m,
            in_range,
            prompt_label: format!("[E] ENTER {}", fac.name.to_uppercase()),
        }
    }
}
