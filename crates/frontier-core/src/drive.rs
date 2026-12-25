use crate::js_math::{js_clamp, js_sign};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

pub const TRACK_RADIUS: f64 = 45.0;
pub const TRACK_HALF_WIDTH: f64 = 2.5;
pub const FIXED_DT: f64 = 1.0 / 60.0;
pub const WHEELBASE: f64 = 2.8;
pub const MAX_STEER: f64 = 0.55;
pub const STEER_LOCK_FALLOFF: f64 = 0.09;
pub const STEER_APPLY_RATE: f64 = 1.8;
pub const STEER_RETURN_RATE: f64 = 3.4;
pub const WALL_CONTACT_SPEED: f64 = 0.75;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DriveInput {
    pub throttle: f64,
    pub brake: f64,
    pub steering: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetrySample {
    pub timestamp: f64,
    pub yaw: f64,
    pub x: f64,
    pub z: f64,
    pub speed: f64,
    pub acceleration: f64,
    pub throttle: f64,
    pub brake: f64,
    pub steering: f64,
    pub lap_progress: f64,
    pub distance: f64,
    pub sector: u8,
    pub lap_time: f64,
    pub valid: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveState {
    pub throttle: f64,
    pub brake: f64,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub speed: f64,
    pub steering: f64,
    pub time: f64,
    pub progress: f64,
    pub next_gate: u8,
    pub sectors: Vec<f64>,
    pub gate_time: f64,
    pub completed: bool,
    pub collisions: u32,
    #[serde(default)]
    pub wall_contact: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepDriveResult {
    pub state: DriveState,
    pub sample: TelemetrySample,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LapSource {
    Visitor,
    Reference,
    Hypothetical,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DriveLapRecord {
    pub state: DriveState,
    pub samples: Vec<TelemetrySample>,
    pub source: LapSource,
}

pub fn new_drive() -> DriveState {
    DriveState {
        throttle: 0.0,
        brake: 0.0,
        x: -TRACK_RADIUS,
        z: 0.0,
        yaw: 0.0,
        speed: 0.0,
        steering: 0.0,
        time: 0.0,
        progress: 0.0,
        next_gate: 1,
        sectors: Vec::new(),
        gate_time: 0.0,
        completed: false,
        collisions: 0,
        wall_contact: false,
    }
}

pub fn steering_lock(speed: f64) -> f64 {
    MAX_STEER / (1.0 + speed.abs() * STEER_LOCK_FALLOFF)
}

pub fn steering_travel(from: f64, target: f64, speed: f64, dt: f64) -> f64 {
    let releasing = target.abs() < from.abs() || target * from < 0.0;
    let rate = if releasing {
        STEER_RETURN_RATE
    } else {
        STEER_APPLY_RATE / (1.0 + speed.abs() * 0.05)
    };
    js_clamp(target - from, -rate * dt, rate * dt)
}

pub fn steer_axis(left: bool, right: bool) -> f64 {
    (if left { 1.0 } else { 0.0 }) - (if right { 1.0 } else { 0.0 })
}

pub fn track_phase(x: f64, z: f64) -> f64 {
    let tau = PI * 2.0;
    (z.atan2(-x) + tau) % tau
}

pub fn step_drive(
    previous: &DriveState,
    input: DriveInput,
    dt_opt: Option<f64>,
) -> StepDriveResult {
    let mut s = previous.clone();
    let dt = js_clamp(dt_opt.unwrap_or(FIXED_DT), 0.0, 1.0 / 30.0);

    if !s.completed {
        let throttle = js_clamp(input.throttle, -1.0, 1.0);
        let brake = js_clamp(input.brake, 0.0, 1.0);
        s.throttle = throttle;
        s.brake = brake;

        let target_steer = js_clamp(input.steering, -1.0, 1.0) * steering_lock(s.speed);
        s.steering += steering_travel(s.steering, target_steer, s.speed, dt);

        let drag = 0.015 * s.speed * s.speed.abs() + 0.35 * js_sign(s.speed);
        s.speed = js_clamp(s.speed + (throttle * 8.0 - drag) * dt, -5.0, 22.0);
        let decel = (s.speed.abs() - brake * 18.0 * dt).max(0.0);
        s.speed = js_sign(s.speed) * decel;

        s.yaw += s.speed / WHEELBASE * s.steering.tan() * dt;
        s.x += s.yaw.sin() * s.speed * dt;
        s.z += s.yaw.cos() * s.speed * dt;

        let radius = s.x.hypot(s.z);
        let safe_radius = js_clamp(
            radius,
            TRACK_RADIUS - TRACK_HALF_WIDTH + 0.8,
            TRACK_RADIUS + TRACK_HALF_WIDTH - 0.8,
        );
        if radius != safe_radius {
            s.x *= safe_radius / radius;
            s.z *= safe_radius / radius;
            if !s.wall_contact {
                s.speed *= WALL_CONTACT_SPEED;
                s.collisions += 1;
            }
            s.wall_contact = true;
        } else {
            s.wall_contact = false;
        }

        let phase_diff = track_phase(s.x, s.z) - track_phase(previous.x, previous.z);
        let delta = phase_diff.sin().atan2(phase_diff.cos());
        s.progress += delta;
        s.time += dt;

        if s.next_gate <= 4 && s.progress >= (f64::from(s.next_gate)) * PI / 2.0 {
            s.sectors.push(s.time - s.gate_time);
            s.gate_time = s.time;
            s.next_gate += 1;
            if s.next_gate == 5 {
                s.completed = true;
            }
        }
    }

    let acceleration = if dt != 0.0 && !dt.is_nan() {
        (s.speed - previous.speed) / dt
    } else {
        0.0
    };

    let sample = TelemetrySample {
        timestamp: s.time,
        yaw: s.yaw,
        x: s.x,
        z: s.z,
        speed: s.speed,
        acceleration,
        throttle: s.throttle,
        brake: s.brake,
        steering: s.steering,
        lap_progress: js_clamp(s.progress / (PI * 2.0), 0.0, 1.0),
        distance: s.progress * TRACK_RADIUS,
        sector: s.next_gate.min(4),
        lap_time: s.time,
        valid: s.collisions == 0,
    };

    StepDriveResult { state: s, sample }
}

pub fn reference_input(s: &DriveState) -> DriveInput {
    let phase = track_phase(s.x, s.z) + 0.18;
    let tx = -TRACK_RADIUS * phase.cos();
    let tz = TRACK_RADIUS * phase.sin();
    let desired = (tx - s.x).atan2(tz - s.z);
    let diff = desired - s.yaw;
    let error = diff.sin().atan2(diff.cos());
    DriveInput {
        throttle: if s.speed < 13.0 { 1.0 } else { 0.0 },
        brake: 0.0,
        steering: js_clamp(error * 2.5, -1.0, 1.0),
    }
}

pub fn generate_reference() -> DriveLapRecord {
    let mut state = new_drive();
    let mut samples = Vec::new();
    for i in 0..(60 * 120) {
        if state.completed {
            break;
        }
        let result = step_drive(&state, reference_input(&state), None);
        state = result.state;
        if i % 6 == 0 || state.completed {
            samples.push(result.sample);
        }
    }
    assert!(state.completed, "Reference lap failed validation");
    DriveLapRecord {
        state,
        samples,
        source: LapSource::Reference,
    }
}
