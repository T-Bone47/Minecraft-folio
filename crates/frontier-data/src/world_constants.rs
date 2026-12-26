use serde::{Deserialize, Serialize};
use std::f64::consts::PI;
use std::sync::LazyLock;

pub const TRACK_RADIUS: f64 = 45.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldBounds {
    pub min_x: i32,
    pub max_x: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub size: i32,
    pub grid_step: i32,
}

pub const WORLD_BOUNDS: WorldBounds = WorldBounds {
    min_x: -55,
    max_x: 55,
    min_z: -55,
    max_z: 55,
    size: 110,
    grid_step: 1,
};

pub static CIRCUIT_WAYPOINTS: LazyLock<Vec<[f64; 3]>> = LazyLock::new(|| {
    (0..96)
        .map(|i| {
            let angle = (i as f64) * PI / 48.0;
            [-TRACK_RADIUS * angle.cos(), 0.0, TRACK_RADIUS * angle.sin()]
        })
        .collect()
});

pub const PIT_LANE_WAYPOINTS: [[f64; 3]; 4] = [
    [-18.0, 0.0, -4.0],
    [-12.0, 0.0, -8.0],
    [-4.0, 0.0, -12.0],
    [6.0, 0.0, -14.0],
];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CinematicCameraPath {
    pub start_pos: [f64; 3],
    pub start_look: [f64; 3],
    pub circuit_pos: [f64; 3],
    pub circuit_look: [f64; 3],
    pub garage_pos: [f64; 3],
    pub garage_look: [f64; 3],
    pub player_spawn_pos: [f64; 3],
    pub player_spawn_look: [f64; 3],
}

pub const CINEMATIC_CAMERA_PATH: CinematicCameraPath = CinematicCameraPath {
    start_pos: [0.0, 28.0, 32.0],
    start_look: [0.0, 0.0, 0.0],
    circuit_pos: [18.0, 14.0, -6.0],
    circuit_look: [0.0, 1.0, 0.0],
    garage_pos: [-12.0, 3.2, 0.0],
    garage_look: [-12.0, 1.4, -8.0],
    player_spawn_pos: [-8.0, 2.0, 4.0],
    player_spawn_look: [-12.0, 1.4, -8.0],
};
