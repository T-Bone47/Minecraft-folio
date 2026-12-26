use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::sync::LazyLock;

const NPC_REGISTRY_JSON: &str = include_str!("../data/npc_registry.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NPCActivityState {
    Idle,
    Walking,
    Typing,
    ReadingTablet,
    Inspecting,
    CarryingEquipment,
    Discussing,
    PlayerInteraction,
    IncidentResponse,
    SafetyClear,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workstation {
    pub id: String,
    pub facility: String,
    pub position: [f64; 3],
    pub facing_yaw: f64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavWaypoint {
    pub id: String,
    pub facility: String,
    pub position: [f64; 3],
    pub connected_waypoint_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NPCTask {
    pub id: String,
    pub role: String,
    pub workstation_id: String,
    pub target_position: [f64; 3],
    pub target_yaw: f64,
    pub activity: NPCActivityState,
    pub duration_s: f64,
    pub prop: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NPCDialogue {
    pub greeting: String,
    pub ambient: String,
    #[serde(default)]
    pub on_lap_completed: Option<String>,
    #[serde(default)]
    pub on_car_approach: Option<String>,
    #[serde(default)]
    pub on_incident: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NPCDefinition {
    pub id: String,
    pub name: String,
    pub role: String,
    pub facility: String,
    pub assigned_station_id: String,
    pub current_station_id: String,
    pub home_position: [f64; 3],
    pub home_yaw: f64,
    pub current_position: [f64; 3],
    pub current_yaw: f64,
    pub activity: NPCActivityState,
    pub held_prop: String,
    pub dialogue: NPCDialogue,
    pub schedule: Vec<NPCTask>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NPCRegistryFile {
    pub workstations: Vec<Workstation>,
    pub nav_waypoints: IndexMap<String, NavWaypoint>,
    pub workforce: Vec<NPCDefinition>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NPCKinematicPose {
    pub phase: f64,
    pub head_yaw: f64,
    pub head_pitch: f64,
    pub torso_lean: f64,
    pub torso_bob: f64,
    pub left_arm_pitch: f64,
    pub left_arm_roll: f64,
    pub right_arm_pitch: f64,
    pub right_arm_roll: f64,
    pub left_leg_pitch: f64,
    pub right_leg_pitch: f64,
    pub tool_pitch: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NPCStateInstance {
    pub definition: NPCDefinition,
    pub current_task_index: usize,
    pub task_timer: f64,
    pub activity: NPCActivityState,
    pub position: [f64; 3],
    pub yaw: f64,
    pub path_waypoints: Vec<[f64; 3]>,
    pub path_index: usize,
    pub held_prop: String,
    pub interrupted_by_player: bool,
    pub safety_override_active: bool,
    pub active_dialogue: String,
}

static NPC_CACHE: LazyLock<NPCRegistryFile> = LazyLock::new(|| {
    serde_json::from_str(NPC_REGISTRY_JSON).expect("valid embedded npc_registry.json")
});

pub fn campus_workstations() -> &'static [Workstation] {
    &NPC_CACHE.workstations
}

pub fn campus_nav_waypoints() -> &'static IndexMap<String, NavWaypoint> {
    &NPC_CACHE.nav_waypoints
}

pub fn campus_workforce_definitions() -> &'static [NPCDefinition] {
    &NPC_CACHE.workforce
}

pub fn get_workstation_by_id(id: &str) -> Option<&'static Workstation> {
    campus_workstations().iter().find(|w| w.id == id)
}

pub fn get_workstations_by_facility(facility: &str) -> Vec<&'static Workstation> {
    campus_workstations()
        .iter()
        .filter(|w| w.facility == facility)
        .collect()
}

fn is_finite_vec3(v: [f64; 3]) -> bool {
    v[0].is_finite() && v[1].is_finite() && v[2].is_finite()
}

/// Plans a local waypoint path matching `lib/npc/workstationRegistry.ts` parity:
/// `connected_waypoint_ids` is preserved on `NavWaypoint` for registry parity, while
/// routing returns nearest start waypoint -> nearest destination waypoint -> destination
/// without BFS/A* graph traversal.
pub fn plan_path(facility: &str, start: [f64; 3], destination: [f64; 3]) -> Vec<[f64; 3]> {
    let direct_dist = (start[0] - destination[0]).hypot(start[2] - destination[2]);
    if direct_dist < 1.8 {
        return vec![destination];
    }

    let facility_wps: Vec<&NavWaypoint> = campus_nav_waypoints()
        .values()
        .filter(|wp| wp.facility == facility)
        .collect();
    if facility_wps.is_empty() {
        return vec![destination];
    }

    let mut nearest_start = facility_wps[0];
    let mut min_start = f64::INFINITY;
    let mut nearest_dest = facility_wps[0];
    let mut min_dest = f64::INFINITY;

    for wp in facility_wps {
        let ds = (start[0] - wp.position[0]).hypot(start[2] - wp.position[2]);
        if ds < min_start {
            min_start = ds;
            nearest_start = wp;
        }
        let dd = (destination[0] - wp.position[0]).hypot(destination[2] - wp.position[2]);
        if dd < min_dest {
            min_dest = dd;
            nearest_dest = wp;
        }
    }

    if nearest_start.id == nearest_dest.id {
        vec![nearest_start.position, destination]
    } else {
        vec![nearest_start.position, nearest_dest.position, destination]
    }
}

pub fn create_initial_pose() -> NPCKinematicPose {
    NPCKinematicPose {
        phase: 0.0,
        head_yaw: 0.0,
        head_pitch: 0.0,
        torso_lean: 0.0,
        torso_bob: 0.0,
        left_arm_pitch: 0.0,
        left_arm_roll: 0.0,
        right_arm_pitch: 0.0,
        right_arm_roll: 0.0,
        left_leg_pitch: 0.0,
        right_leg_pitch: 0.0,
        tool_pitch: 0.0,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_npc_pose(
    mut pose: NPCKinematicPose,
    dt: f64,
    time: f64,
    activity: NPCActivityState,
    speed: f64,
    look_at_target: Option<[f64; 3]>,
    npc_position: [f64; 3],
    npc_yaw: f64,
) -> NPCKinematicPose {
    let clamped_dt = if dt.is_finite() {
        dt.clamp(0.001, 0.1)
    } else {
        0.016
    };
    let safe_time = if time.is_finite() { time } else { 0.0 };
    let safe_speed = if speed.is_finite() { speed } else { 0.0 };
    let safe_yaw = if npc_yaw.is_finite() { npc_yaw } else { 0.0 };
    let blend = 1.0 - (-14.0 * clamped_dt).exp();

    if safe_speed > 0.05 {
        pose.phase += clamped_dt * (safe_speed * 4.2);
    } else {
        pose.phase += clamped_dt * 1.5;
    }

    let (mut t_head_yaw, mut t_head_pitch) = (0.0, 0.0);
    let t_torso_lean;
    let mut t_torso_bob = 0.0;
    let (t_la_p, mut t_la_r, t_ra_p, mut t_ra_r);
    t_la_r = 0.0;
    t_ra_r = 0.0;
    let (mut t_ll_p, mut t_rl_p, mut t_tool_p) = (0.0, 0.0, 0.0);

    if let Some(target) = look_at_target
        && is_finite_vec3(target)
        && is_finite_vec3(npc_position)
    {
        let dx = target[0] - npc_position[0];
        let dz = target[2] - npc_position[2];
        let dy = target[1] - (npc_position[1] + 1.6);
        let mut delta_yaw = dx.atan2(dz) - safe_yaw;
        // Bounded angle normalization into [-PI, PI]
        let tau = std::f64::consts::PI * 2.0;
        if delta_yaw.is_finite() {
            delta_yaw = (delta_yaw + std::f64::consts::PI).rem_euclid(tau) - std::f64::consts::PI;
        } else {
            delta_yaw = 0.0;
        }
        let dist_xz = dx.hypot(dz);
        let delta_pitch = -dy.atan2(dist_xz.max(0.5));
        t_head_yaw = if delta_yaw.is_finite() {
            delta_yaw.clamp(-0.75, 0.75)
        } else {
            0.0
        };
        t_head_pitch = if delta_pitch.is_finite() {
            delta_pitch.clamp(-0.35, 0.35)
        } else {
            0.0
        };
    }

    match activity {
        NPCActivityState::Walking => {
            let stride = pose.phase.sin() * (safe_speed * 0.45 + 0.15).min(0.65);
            t_ll_p = stride;
            t_rl_p = -stride;
            t_la_p = -stride * 0.75;
            t_ra_p = stride * 0.75;
            t_torso_lean = (safe_speed * 0.05).min(0.12);
            t_torso_bob = pose.phase.sin().abs() * 0.035;
            if look_at_target.is_none() {
                t_head_pitch = 0.04;
            }
        }
        NPCActivityState::Typing => {
            t_torso_lean = 0.08;
            t_torso_bob = (safe_time * 2.0).sin() * 0.005;
            t_head_pitch = 0.22;
            t_la_p = -1.1 + (safe_time * 12.0).sin() * 0.04;
            t_la_r = 0.22;
            t_ra_p = -1.1 + (safe_time * 12.0 + 0.5).cos() * 0.04;
            t_ra_r = -0.22;
        }
        NPCActivityState::ReadingTablet => {
            t_torso_lean = 0.05;
            t_head_pitch = 0.32;
            t_la_p = -1.25;
            t_la_r = 0.28;
            t_ra_p = -0.95 + (safe_time * 3.5).sin() * 0.03;
            t_ra_r = -0.18;
        }
        NPCActivityState::Inspecting => {
            let torque = (safe_time * 4.5).sin() * 0.08;
            t_torso_lean = 0.38;
            t_torso_bob = -0.04;
            t_head_pitch = 0.42;
            t_la_p = -0.3;
            t_la_r = 0.15;
            t_ra_p = -0.85 + torque;
            t_ra_r = -0.15;
            t_tool_p = torque * 1.5;
        }
        NPCActivityState::CarryingEquipment => {
            let sway = (safe_time * 2.5).sin() * 0.02;
            t_torso_lean = 0.04;
            t_la_p = -0.45 + sway;
            t_la_r = 0.15;
            t_ra_p = -0.45 - sway;
            t_ra_r = -0.15;
        }
        NPCActivityState::Discussing => {
            t_torso_lean = 0.02;
            t_head_pitch = 0.05 + (safe_time * 3.0).sin() * 0.06;
            t_la_p = -0.25;
            t_ra_p = -0.65 + (safe_time * 2.2).sin() * 0.18;
            t_ra_r = -0.25;
        }
        NPCActivityState::PlayerInteraction => {
            t_torso_lean = 0.02;
            t_la_p = -0.2;
            t_ra_p = -0.55;
            t_ra_r = -0.3;
        }
        NPCActivityState::IncidentResponse => {
            t_torso_lean = 0.12;
            t_head_pitch = 0.05;
            t_la_p = -0.4;
            t_ra_p = -0.7;
        }
        NPCActivityState::SafetyClear => {
            t_torso_lean = -0.04;
            t_head_pitch = 0.02;
            t_la_p = -0.15;
            t_ra_p = -0.45;
            t_ra_r = -0.4;
        }
        NPCActivityState::Idle => {
            let breathe = (safe_time * 1.8).sin() * 0.012;
            t_torso_lean = 0.02;
            t_torso_bob = breathe;
            t_head_yaw = (safe_time * 0.6).sin() * 0.04;
            t_la_p = -0.12 + breathe * 2.0;
            t_ra_p = -0.12 - breathe * 2.0;
        }
    }

    pose.head_yaw += (t_head_yaw - pose.head_yaw) * blend;
    pose.head_pitch += (t_head_pitch - pose.head_pitch) * blend;
    pose.torso_lean += (t_torso_lean - pose.torso_lean) * blend;
    pose.torso_bob += (t_torso_bob - pose.torso_bob) * blend;
    pose.left_arm_pitch += (t_la_p - pose.left_arm_pitch) * blend;
    pose.left_arm_roll += (t_la_r - pose.left_arm_roll) * blend;
    pose.right_arm_pitch += (t_ra_p - pose.right_arm_pitch) * blend;
    pose.right_arm_roll += (t_ra_r - pose.right_arm_roll) * blend;
    pose.left_leg_pitch += (t_ll_p - pose.left_leg_pitch) * blend;
    pose.right_leg_pitch += (t_rl_p - pose.right_leg_pitch) * blend;
    pose.tool_pitch += (t_tool_p - pose.tool_pitch) * blend;
    pose
}

pub fn initialize_workforce() -> BTreeMap<String, NPCStateInstance> {
    campus_workforce_definitions()
        .iter()
        .map(|def| {
            (
                def.id.clone(),
                NPCStateInstance {
                    definition: def.clone(),
                    current_task_index: 0,
                    task_timer: 0.0,
                    activity: def.activity,
                    position: def.home_position,
                    yaw: def.home_yaw,
                    path_waypoints: Vec::new(),
                    path_index: 0,
                    held_prop: def.held_prop.clone(),
                    interrupted_by_player: false,
                    safety_override_active: false,
                    active_dialogue: def.dialogue.ambient.clone(),
                },
            )
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub fn step_npc_workforce(
    instances: &mut BTreeMap<String, NPCStateInstance>,
    dt: f64,
    is_player_driving: bool,
    is_player_nearby_f1_car: bool,
    player_pos: [f64; 3],
    interacted_npc_id: Option<&str>,
    lap_completed_triggered: bool,
    pipeline_fault_active: bool,
) {
    let clamped_dt = if dt.is_finite() {
        dt.clamp(0.0, 0.25)
    } else {
        0.0
    };
    let safe_player_pos = is_finite_vec3(player_pos).then_some(player_pos);

    for (id, npc) in instances.iter_mut() {
        if interacted_npc_id == Some(id.as_str()) {
            npc.interrupted_by_player = true;
            npc.activity = NPCActivityState::PlayerInteraction;
            if let Some(pp) = safe_player_pos
                && is_finite_vec3(npc.position)
            {
                let dx = pp[0] - npc.position[0];
                let dz = pp[2] - npc.position[2];
                let yaw = dx.atan2(dz);
                if yaw.is_finite() {
                    npc.yaw = yaw;
                }
            }
            npc.active_dialogue = npc.definition.dialogue.greeting.clone();
            continue;
        } else if npc.interrupted_by_player {
            npc.interrupted_by_player = false;
            if let Some(task) = npc.definition.schedule.get(npc.current_task_index) {
                npc.activity = task.activity;
                npc.held_prop = task.prop.clone();
            }
            npc.active_dialogue = npc.definition.dialogue.ambient.clone();
        }

        let is_car_station = npc
            .definition
            .schedule
            .get(npc.current_task_index)
            .is_some_and(|t| t.workstation_id.starts_with("ws_garage_car_"));

        if (is_player_driving || is_player_nearby_f1_car)
            && npc.definition.role == "vehicle_technician"
            && is_car_station
        {
            npc.safety_override_active = true;
            if let Some(safety) = get_workstation_by_id("ws_garage_safety_curb")
                && is_finite_vec3(safety.position)
                && is_finite_vec3(npc.position)
            {
                let dx = safety.position[0] - npc.position[0];
                let dz = safety.position[2] - npc.position[2];
                let dist = dx.hypot(dz);
                if dist.is_finite() && dist > 0.4 {
                    npc.activity = NPCActivityState::Walking;
                    let yaw = dx.atan2(dz);
                    if yaw.is_finite() {
                        npc.yaw = yaw;
                        let speed = 1.6;
                        npc.position[0] += npc.yaw.sin() * speed * clamped_dt;
                        npc.position[2] += npc.yaw.cos() * speed * clamped_dt;
                    }
                } else {
                    npc.activity = NPCActivityState::SafetyClear;
                    npc.yaw = safety.facing_yaw;
                    npc.held_prop = "none".to_string();
                    npc.active_dialogue = npc
                        .definition
                        .dialogue
                        .on_car_approach
                        .clone()
                        .unwrap_or_else(|| {
                            "Track is live! Stand clear of vehicle departure zone.".to_string()
                        });
                }
            }
            continue;
        } else if npc.safety_override_active && !is_player_driving && !is_player_nearby_f1_car {
            npc.safety_override_active = false;
            if let Some(task) = npc.definition.schedule.get(npc.current_task_index) {
                npc.activity = task.activity;
                npc.held_prop = task.prop.clone();
            }
            npc.active_dialogue = npc.definition.dialogue.ambient.clone();
        }

        if lap_completed_triggered && id == "npc_marcus_vance" {
            if let Some(msg) = &npc.definition.dialogue.on_lap_completed {
                npc.active_dialogue = msg.clone();
            }
            if let Some(ws) = get_workstation_by_id("ws_garage_telemetry") {
                npc.yaw = ws.facing_yaw;
            }
            npc.activity = NPCActivityState::Typing;
            npc.held_prop = "tablet".to_string();
            continue;
        }

        if pipeline_fault_active && id == "npc_viktor_cole" {
            if let Some(msg) = &npc.definition.dialogue.on_incident {
                npc.active_dialogue = msg.clone();
            }
            npc.activity = NPCActivityState::IncidentResponse;
            continue;
        }

        let Some(current_task) = npc.definition.schedule.get(npc.current_task_index).cloned()
        else {
            continue;
        };

        if npc.path_index < npc.path_waypoints.len() {
            npc.activity = NPCActivityState::Walking;
            let target_wp = npc.path_waypoints[npc.path_index];
            if !is_finite_vec3(target_wp) || !is_finite_vec3(npc.position) {
                npc.path_index += 1;
                continue;
            }
            let dx = target_wp[0] - npc.position[0];
            let dz = target_wp[2] - npc.position[2];
            let dist = dx.hypot(dz);
            if !dist.is_finite() || dist < 0.3 {
                npc.path_index += 1;
                if npc.path_index >= npc.path_waypoints.len() {
                    npc.path_waypoints.clear();
                    npc.path_index = 0;
                    if is_finite_vec3(current_task.target_position) {
                        npc.position = current_task.target_position;
                    }
                    if current_task.target_yaw.is_finite() {
                        npc.yaw = current_task.target_yaw;
                    }
                    npc.activity = current_task.activity;
                    npc.held_prop = current_task.prop;
                    npc.task_timer = 0.0;
                }
            } else {
                let angle = dx.atan2(dz);
                if angle.is_finite() {
                    npc.yaw = angle;
                    let walk_speed = 1.4;
                    npc.position[0] += angle.sin() * walk_speed * clamped_dt;
                    npc.position[2] += angle.cos() * walk_speed * clamped_dt;
                }
            }
            continue;
        }

        npc.activity = current_task.activity;
        npc.held_prop = current_task.prop;
        npc.task_timer += clamped_dt;

        if npc.task_timer >= current_task.duration_s && !npc.definition.schedule.is_empty() {
            npc.task_timer = 0.0;
            npc.current_task_index = (npc.current_task_index + 1) % npc.definition.schedule.len();
            let next_task = &npc.definition.schedule[npc.current_task_index];
            npc.path_waypoints = plan_path(
                &npc.definition.facility,
                npc.position,
                next_task.target_position,
            );
            npc.path_index = 0;
            npc.activity = NPCActivityState::Walking;
        }
    }
}
