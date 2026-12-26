use frontier_data::FACILITIES;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JourneyId {
    Recruiter,
    Developer,
    Aiml,
    Enthusiast,
    Explorer,
}

impl JourneyId {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Recruiter => "recruiter",
            Self::Developer => "developer",
            Self::Aiml => "aiml",
            Self::Enthusiast => "enthusiast",
            Self::Explorer => "explorer",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TourLength {
    Short,
    Long,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JourneySpec {
    pub name: &'static str,
    pub description: &'static str,
    pub short: Vec<&'static str>,
    pub long: Vec<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuideEntry {
    pub name: &'static str,
    pub intro: &'static str,
    pub station: &'static str,
}

static JOURNEYS_CACHE: LazyLock<IndexMap<&'static str, JourneySpec>> = LazyLock::new(|| {
    let mut map = IndexMap::new();
    map.insert(
        "recruiter",
        JourneySpec {
            name: "Recruiter",
            description: "Meet Asish, inspect evidence, then reach resume and contact.",
            short: vec!["hq", "telemetry", "garage"],
            long: vec!["hq", "telemetry", "garage", "aiml", "simulation"],
        },
    );
    map.insert(
        "developer",
        JourneySpec {
            name: "Developer",
            description: "Trace architecture, inspect implementation and review tests and limitations.",
            short: vec!["telemetry", "aiml", "hq"],
            long: vec!["telemetry", "aiml", "simulation", "operations", "hq"],
        },
    );
    map.insert(
        "aiml",
        JourneySpec {
            name: "AI/ML engineer",
            description: "Inspect dataset splits, evaluate fitted models and baselines, then examine reproducibility, inference boundaries and source evidence.",
            short: vec!["aiml", "telemetry", "hq"],
            long: vec!["aiml", "telemetry", "simulation", "hq"],
        },
    );
    map.insert(
        "enthusiast",
        JourneySpec {
            name: "Motorsport engineer",
            description: "Drive a lap, inspect cockpit controls and sector traces, then review vehicle-model limits, race strategy and telemetry evidence.",
            short: vec!["garage", "aiml", "telemetry"],
            long: vec!["garage", "simulation", "aiml", "telemetry", "operations"],
        },
    );
    map.insert(
        "explorer",
        JourneySpec {
            name: "Explorer",
            description: "Meet the campus guides and discover the engineering facilities.",
            short: vec!["garage", "telemetry", "aiml"],
            long: FACILITIES.iter().map(|f| f.id.as_str()).collect(),
        },
    );
    map
});

static GUIDE_TEXT_CACHE: LazyLock<IndexMap<&'static str, GuideEntry>> = LazyLock::new(|| {
    let mut map = IndexMap::new();
    map.insert("hq", GuideEntry { name: "Campus guide", intro: "Start with the professional profile, then inspect the evidence gallery. The direct recruiter page includes education, experience and contact.", station: "visitor_gallery" });
    map.insert("garage", GuideEntry { name: "Motorsport engineer", intro: "Inspect the original voxel chassis. Drive through four ordered gates, then compare your measured sectors with the reference.", station: "f1_car_inspect" });
    map.insert("telemetry", GuideEntry { name: "Systems engineer", intro: "Follow provider data through the architecture exhibit. Then diagnose a fault in the local event-pipeline mission.", station: "pipeline_observatory" });
    map.insert("aiml", GuideEntry { name: "AI researcher", intro: "Inspect the dataset split before training. Compare holdout metrics with a baseline; synthetic results do not prove external project accuracy.", station: "ml_playground" });
    map.insert("simulation", GuideEntry { name: "Simulation guide", intro: "Inspect the lap model and its limitations. The driving demonstration uses a simpler model than the linked solver project.", station: "simulation_runner" });
    map.insert("operations", GuideEntry { name: "Strategy guide", intro: "Inspect the project decisions and current scope. The race-manager project remains in development.", station: "strategy_board" });
    map
});

pub fn journeys() -> &'static IndexMap<&'static str, JourneySpec> {
    &JOURNEYS_CACHE
}

pub fn guide_text() -> &'static IndexMap<&'static str, GuideEntry> {
    &GUIDE_TEXT_CACHE
}

pub fn tour_route(id: JourneyId, length: TourLength) -> &'static [&'static str] {
    let spec = &JOURNEYS_CACHE[id.as_str()];
    match length {
        TourLength::Short => &spec.short,
        TourLength::Long => &spec.long,
    }
}

pub fn reached_facility(id: &str, pos: [f64; 3]) -> bool {
    FACILITIES.iter().find(|f| f.id == id).is_some_and(|f| {
        (pos[0] - f.approach_position[0]).hypot(pos[2] - f.approach_position[2]) < 6.0
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MissionStatus {
    Available,
    Active,
    Paused,
    Completed,
    Failed,
    Reset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionProgress {
    pub status: MissionStatus,
    pub step: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionEvent {
    Start,
    Pause,
    Resume,
    Reset,
    Fail,
    Objective(String),
}

pub fn initial_progress() -> MissionProgress {
    MissionProgress {
        status: MissionStatus::Available,
        step: 0,
    }
}

fn mission_events(id: &str) -> &'static [&'static str] {
    match id {
        "drive" => &["inspect", "lap", "review"],
        "experiment" => &["inspect", "evaluate", "compare"],
        "system" => &["inspect", "repair", "validate"],
        _ => &[],
    }
}

pub fn transition_mission(
    id: &str,
    state: MissionProgress,
    event: MissionEvent,
) -> MissionProgress {
    let events = mission_events(id);
    if events.is_empty() {
        return state;
    }
    match event {
        MissionEvent::Reset => MissionProgress {
            status: MissionStatus::Reset,
            step: 0,
        },
        MissionEvent::Start => {
            if matches!(
                state.status,
                MissionStatus::Available | MissionStatus::Reset | MissionStatus::Failed
            ) {
                MissionProgress {
                    status: MissionStatus::Active,
                    step: 0,
                }
            } else {
                state
            }
        }
        MissionEvent::Pause if state.status == MissionStatus::Active => MissionProgress {
            status: MissionStatus::Paused,
            step: state.step,
        },
        MissionEvent::Resume if state.status == MissionStatus::Paused => MissionProgress {
            status: MissionStatus::Active,
            step: state.step,
        },
        MissionEvent::Fail if state.status == MissionStatus::Active => MissionProgress {
            status: MissionStatus::Failed,
            step: state.step,
        },
        MissionEvent::Objective(name) if state.status == MissionStatus::Active => {
            if events.get(state.step) == Some(&name.as_str()) {
                let next_step = state.step + 1;
                MissionProgress {
                    step: next_step,
                    status: if next_step == events.len() {
                        MissionStatus::Completed
                    } else {
                        MissionStatus::Active
                    },
                }
            } else {
                state
            }
        }
        _ => state,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvatarPose {
    pub phase: f64,
    pub left_leg: f64,
    pub right_leg: f64,
    pub left_arm: f64,
    pub right_arm: f64,
    pub lean: f64,
    pub bob: f64,
    pub landing: f64,
    pub grounded: bool,
}

pub fn create_avatar_pose() -> AvatarPose {
    AvatarPose {
        phase: 0.0,
        left_leg: 0.0,
        right_leg: 0.0,
        left_arm: 0.0,
        right_arm: 0.0,
        lean: 0.0,
        bob: 0.0,
        landing: 0.0,
        grounded: true,
    }
}

pub fn step_avatar_pose(
    mut p: AvatarPose,
    dt: f64,
    speed: f64,
    grounded: bool,
    vy: f64,
    interacting: bool,
    reduced: bool,
) -> AvatarPose {
    let clamped_dt = if dt.is_finite() {
        dt.clamp(0.0, 0.1)
    } else {
        0.0
    };
    let blend = 1.0 - (-16.0 * clamped_dt).exp();
    if grounded && !p.grounded {
        p.landing = 1.0;
    }
    p.grounded = grounded;
    p.landing = (p.landing - clamped_dt * 6.0).max(0.0);
    p.phase += clamped_dt * if speed > 0.08 { speed * 3.4 } else { 1.8 };
    let swing = p.phase.sin() * (speed * 0.1).min(0.72);
    let leg = if grounded {
        swing
    } else if vy > 0.0 {
        -0.42
    } else {
        -0.18
    };
    p.left_leg += (leg - p.left_leg) * blend;
    p.right_leg += (if grounded { -swing } else { 0.3 } - p.right_leg) * blend;
    p.left_arm += (if interacting {
        -0.9
    } else if grounded {
        -swing * 0.75
    } else {
        0.4
    } - p.left_arm)
        * blend;
    p.right_arm += (if interacting {
        -1.1
    } else if grounded {
        swing * 0.75
    } else {
        0.4
    } - p.right_arm)
        * blend;
    p.lean += (if grounded {
        (speed * 0.016).min(0.12)
    } else if vy > 0.0 {
        -0.08
    } else {
        0.1
    } - p.lean)
        * blend;
    p.bob = if reduced {
        0.0
    } else if grounded {
        let walk_bob = if speed > 0.08 {
            p.phase.sin().abs() * 0.018
        } else {
            p.phase.sin() * 0.004
        };
        walk_bob - p.landing * 0.035
    } else {
        0.0
    };
    p
}
