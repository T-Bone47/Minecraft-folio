use crate::drive::{DriveLapRecord, TRACK_RADIUS, generate_reference};
use crate::js_math::{format_fixed, js_math_round, round_decimals};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

static CACHED_REFERENCE_LAP: LazyLock<DriveLapRecord> = LazyLock::new(generate_reference);

pub fn get_ghost_lap_reference() -> &'static DriveLapRecord {
    &CACHED_REFERENCE_LAP
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GhostCarState {
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub speed: f64,
    pub time: f64,
    pub progress: f64,
    pub throttle: f64,
    pub brake: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GhostDeltaResult {
    pub delta_seconds: f64,
    pub formatted_delta: String,
    pub is_ahead: bool,
    pub ghost_speed_kmh: i64,
    pub player_speed_kmh: i64,
    pub speed_delta_kmh: i64,
}

pub fn sample_ghost_car_at_progress(progress: f64) -> GhostCarState {
    let samples = &get_ghost_lap_reference().samples;
    if samples.is_empty() {
        return GhostCarState {
            x: -TRACK_RADIUS,
            z: 0.0,
            yaw: 0.0,
            speed: 0.0,
            time: 0.0,
            progress: 0.0,
            throttle: 0.0,
            brake: 0.0,
        };
    }

    let p = progress.clamp(0.0, 1.0);
    let mut lower = &samples[0];
    let mut upper = &samples[samples.len() - 1];

    for i in 0..samples.len().saturating_sub(1) {
        if samples[i].lap_progress <= p && samples[i + 1].lap_progress >= p {
            lower = &samples[i];
            upper = &samples[i + 1];
            break;
        }
    }

    let raw_span = upper.lap_progress - lower.lap_progress;
    let span = if raw_span == 0.0 { 0.001 } else { raw_span };
    let alpha = ((p - lower.lap_progress) / span).clamp(0.0, 1.0);

    GhostCarState {
        x: lower.x + (upper.x - lower.x) * alpha,
        z: lower.z + (upper.z - lower.z) * alpha,
        yaw: lower.yaw + (upper.yaw - lower.yaw) * alpha,
        speed: lower.speed + (upper.speed - lower.speed) * alpha,
        time: lower.timestamp + (upper.timestamp - lower.timestamp) * alpha,
        progress: p,
        throttle: lower.throttle + (upper.throttle - lower.throttle) * alpha,
        brake: lower.brake + (upper.brake - lower.brake) * alpha,
    }
}

pub fn compute_ghost_lap_delta(
    player_time: f64,
    player_progress: f64,
    player_speed: f64,
) -> GhostDeltaResult {
    let ghost = sample_ghost_car_at_progress(player_progress);
    let delta = player_time - ghost.time;

    let player_speed_kmh = player_speed.abs() * 3.6;
    let ghost_speed_kmh = ghost.speed.abs() * 3.6;

    let is_ahead = delta <= 0.0;
    let sign = if delta > 0.0 { "+" } else { "-" };
    let abs_delta = format_fixed(delta.abs(), 2);

    GhostDeltaResult {
        delta_seconds: round_decimals(delta, 2),
        formatted_delta: format!("{sign}{abs_delta}s"),
        is_ahead,
        ghost_speed_kmh: js_math_round(ghost_speed_kmh) as i64,
        player_speed_kmh: js_math_round(player_speed_kmh) as i64,
        speed_delta_kmh: js_math_round(player_speed_kmh - ghost_speed_kmh) as i64,
    }
}
