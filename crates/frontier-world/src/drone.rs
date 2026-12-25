use bevy::prelude::*;

pub const TOUR_DURATION_SECONDS: f32 = 42.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TourWaypoint {
    pub pos: [f32; 3],
    pub look_at: [f32; 3],
    pub title: &'static str,
    pub facility: &'static str,
}

pub const TOUR_WAYPOINTS: [TourWaypoint; 7] = [
    TourWaypoint {
        pos: [0.0, 15.0, 26.0],
        look_at: [0.0, 2.0, 0.0],
        title: "CAMPUS CENTRAL PLAZA",
        facility: "Central Landmark",
    },
    TourWaypoint {
        pos: [-12.0, 6.5, 6.0],
        look_at: [-12.0, 1.2, -8.0],
        title: "RACE ENGINEERING GARAGE",
        facility: "RaceMind-AI",
    },
    TourWaypoint {
        pos: [14.0, 11.0, -8.0],
        look_at: [14.0, 4.0, -18.0],
        title: "LIVE TELEMETRY TOWER",
        facility: "Live F1 Intelligence",
    },
    TourWaypoint {
        pos: [22.0, 7.5, 18.0],
        look_at: [22.0, 2.2, 8.0],
        title: "VEHICLE SIMULATION LAB",
        facility: "F1 Lap-Time Simulator",
    },
    TourWaypoint {
        pos: [-12.0, 9.0, 6.0],
        look_at: [-12.0, 3.0, 14.0],
        title: "TEAM OPERATIONS HQ",
        facility: "F1 Race Manager",
    },
    TourWaypoint {
        pos: [0.0, 9.0, 15.0],
        look_at: [0.0, 3.0, 24.0],
        title: "AI & ML RESEARCH LAB",
        facility: "VyaparPulse / SAKSHAM / EA FC",
    },
    TourWaypoint {
        pos: [-15.0, 10.0, -13.0],
        look_at: [-26.0, 4.0, -22.0],
        title: "ENGINEERING HQ MONOLITH",
        facility: "Asish Oliver M Credentials",
    },
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DroneTourSample {
    pub pos: Vec3,
    pub look_at: Vec3,
    pub progress: f32,
}

#[derive(Resource, Debug, Default, Clone)]
pub struct DroneTourState {
    pub elapsed: f32,
    pub active: bool,
}

/// Evaluates a closed Catmull-Rom spline with uniform parameterization (matching Three.js
/// `CatmullRomCurve3(points, false, "catmullrom", 0.4)` where `points` closes back to `points[0]`).
fn catmull_rom_point(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let t2 = t * t;
    let t3 = t2 * t;
    let v0 = (p2 - p0) * 0.4;
    let v1 = (p3 - p1) * 0.4;
    (2.0 * p1 - 2.0 * p2 + v0 + v1) * t3 + (-3.0 * p1 + 3.0 * p2 - 2.0 * v0 - v1) * t2 + v0 * t + p1
}

fn eval_closed_spline(points: &[Vec3], progress: f32) -> Vec3 {
    let seg_count = points.len();
    if seg_count == 0 {
        return Vec3::ZERO;
    }
    let u = progress.clamp(0.0, 1.0) * seg_count as f32;
    let idx = (u.floor() as usize).min(seg_count - 1);
    let local_t = if progress >= 1.0 { 1.0 } else { u - idx as f32 };
    let get = |i: isize| points[i.rem_euclid(seg_count as isize) as usize];
    let p0 = get(idx as isize - 1);
    let p1 = get(idx as isize);
    let p2 = get(idx as isize + 1);
    let p3 = get(idx as isize + 2);
    catmull_rom_point(p0, p1, p2, p3, local_t)
}

pub fn sample_drone_tour(elapsed_secs: f32) -> DroneTourSample {
    let progress = (elapsed_secs / TOUR_DURATION_SECONDS).clamp(0.0, 1.0);
    let pos_pts: Vec<Vec3> = TOUR_WAYPOINTS
        .iter()
        .map(|w| Vec3::from_array(w.pos))
        .collect();
    let look_pts: Vec<Vec3> = TOUR_WAYPOINTS
        .iter()
        .map(|w| Vec3::from_array(w.look_at))
        .collect();
    DroneTourSample {
        pos: eval_closed_spline(&pos_pts, progress),
        look_at: eval_closed_spline(&look_pts, progress),
        progress,
    }
}
