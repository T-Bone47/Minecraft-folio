use crate::drive::{TRACK_HALF_WIDTH, TRACK_RADIUS};
use crate::js_math::js_math_round;
use frontier_data::facilities::{CollisionBox, Doorway, DoorwayAxis, FACILITIES};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

pub const CAMPUS_HALF_EXTENT: f64 = 50.0;
pub const CAMPUS_ISLAND_RADIUS: f64 = 52.0;
pub const PLAYER_CLAMP_RADIUS: f64 = 49.0;
pub const HILL_START_RADIUS: f64 = 26.0;
pub const BLOCK_SIZE: f64 = 1.0;
pub const SURFACE_OFFSET: f64 = BLOCK_SIZE / 2.0;
pub const MAX_HILL_HEIGHT: i32 = 3;
pub const CHUNK_SIZE: f64 = 16.0;

const HILL_THRESHOLD_3: f64 = 2.6;
const HILL_THRESHOLD_2: f64 = 1.5;
const HILL_THRESHOLD_1: f64 = 0.65;
const HILL_RAMP_RATE: f64 = 0.3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PondSpec {
    pub x: f64,
    pub z: f64,
    pub radius: f64,
    pub floor_y: i32,
    pub water_top_y: f64,
}

pub const POND: PondSpec = PondSpec {
    x: 6.0,
    z: -2.0,
    radius: 5.5,
    floor_y: -1,
    water_top_y: 0.2,
};

struct PathSegment {
    axis: DoorwayAxis,
    at: f64,
    from: f64,
    to: f64,
}

const PATHS: [PathSegment; 6] = [
    PathSegment {
        axis: DoorwayAxis::X,
        at: -12.0,
        from: 0.0,
        to: 14.0,
    },
    PathSegment {
        axis: DoorwayAxis::Z,
        at: -8.0,
        from: -16.0,
        to: -12.0,
    },
    PathSegment {
        axis: DoorwayAxis::X,
        at: 0.0,
        from: 6.0,
        to: 20.0,
    },
    PathSegment {
        axis: DoorwayAxis::Z,
        at: 8.0,
        from: 12.0,
        to: 20.0,
    },
    PathSegment {
        axis: DoorwayAxis::X,
        at: 14.0,
        from: -14.0,
        to: -8.0,
    },
    PathSegment {
        axis: DoorwayAxis::Z,
        at: -20.0,
        from: -25.0,
        to: -20.0,
    },
];

pub const TREE_POSITIONS: [(i32, i32); 15] = [
    (-24, 26),
    (-28, 22),
    (-18, 32),
    (10, 28),
    (16, 26),
    (26, 22),
    (30, -4),
    (28, -14),
    (22, -28),
    (-6, -28),
    (4, -30),
    (-32, -8),
    (-34, 8),
    (2, -8),
    (14, -4),
];

pub static COLLISION_BOXES: LazyLock<Vec<CollisionBox>> = LazyLock::new(|| {
    let mut boxes: Vec<CollisionBox> = FACILITIES
        .iter()
        .flat_map(|f| f.collision.iter().cloned())
        .collect();
    boxes.push(CollisionBox {
        min_x: -19.6,
        max_x: -18.4,
        min_z: -14.0,
        max_z: 14.0,
        doorways: Some(vec![Doorway {
            axis: DoorwayAxis::Z,
            from: 6.0,
            to: 11.0,
        }]),
    });
    boxes
});

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColumnKind {
    Grass,
    Path,
    Pond,
    Void,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerrainColumn {
    pub height: i32,
    pub surface_y: f64,
    pub kind: ColumnKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point2D {
    pub x: f64,
    pub z: f64,
}

pub fn is_circuit_area(x: f64, z: f64) -> bool {
    let dx = x / 24.0;
    let dz = z / 18.0;
    let r = (dx * dx + dz * dz).sqrt();
    (r > 0.65 && r < 1.35) || (x.hypot(z) - TRACK_RADIUS).abs() <= TRACK_HALF_WIDTH + 4.5
}

pub fn is_path_area(x: f64, z: f64) -> bool {
    PATHS.iter().any(|p| match p.axis {
        DoorwayAxis::X => (x - p.at).abs() <= 1.0 && z >= p.from && z <= p.to,
        DoorwayAxis::Z => (z - p.at).abs() <= 1.0 && x >= p.from && x <= p.to,
    })
}

pub fn get_facility_pad(facility_id: &str) -> Option<[f64; 4]> {
    FACILITIES
        .iter()
        .find(|f| f.id == facility_id)
        .map(|f| f.pad)
}

pub fn is_facility_area(x: f64, z: f64) -> bool {
    FACILITIES.iter().any(|f| {
        let pad = f.pad;
        x >= pad[0] && x <= pad[1] && z >= pad[2] && z <= pad[3]
    })
}

fn is_inside_doorway(b: &CollisionBox, x: f64, z: f64) -> bool {
    let Some(doorways) = &b.doorways else {
        return false;
    };
    for doorway in doorways {
        let (coord, cross, cross_min, cross_max) = match doorway.axis {
            DoorwayAxis::X => (x, z, b.min_z, b.max_z),
            DoorwayAxis::Z => (z, x, b.min_x, b.max_x),
        };
        if coord >= doorway.from && coord <= doorway.to && cross >= cross_min && cross <= cross_max
        {
            return true;
        }
    }
    false
}

pub fn collides_at(x: f64, z: f64, radius: f64) -> bool {
    for b in COLLISION_BOXES.iter() {
        if x + radius <= b.min_x
            || x - radius >= b.max_x
            || z + radius <= b.min_z
            || z - radius >= b.max_z
        {
            continue;
        }
        if !is_inside_doorway(b, x, z) {
            return true;
        }
    }
    false
}

pub fn is_inside_island(x: f64, z: f64) -> bool {
    (x * x + z * z).sqrt() <= CAMPUS_ISLAND_RADIUS
}

pub fn is_pond_area(x: f64, z: f64) -> bool {
    let dx = x - POND.x;
    let dz = z - POND.z;
    (dx * dx + dz * dz).sqrt() < POND.radius
}

pub fn is_flattened_area(x: f64, z: f64) -> bool {
    is_circuit_area(x, z) || is_facility_area(x, z) || is_path_area(x, z)
}

fn hill_noise(x: f64, z: f64, dist_from_center: f64) -> f64 {
    let ramp = if dist_from_center > HILL_START_RADIUS {
        (dist_from_center - HILL_START_RADIUS) * HILL_RAMP_RATE
    } else {
        0.0
    };
    (x * 0.12).sin() * 1.5 + (z * 0.12).cos() * 1.5 + ramp
}

pub fn quantize_hill_height(noise: f64) -> i32 {
    if noise > HILL_THRESHOLD_3 {
        3
    } else if noise > HILL_THRESHOLD_2 {
        2
    } else if noise > HILL_THRESHOLD_1 {
        1
    } else {
        0
    }
}

pub fn sample_column(x: i32, z: i32) -> TerrainColumn {
    let xf = f64::from(x);
    let zf = f64::from(z);
    let dist = (xf * xf + zf * zf).sqrt();

    if dist > CAMPUS_ISLAND_RADIUS {
        return TerrainColumn {
            height: 0,
            surface_y: 0.0,
            kind: ColumnKind::Void,
        };
    }

    if is_pond_area(xf, zf) {
        return TerrainColumn {
            height: POND.floor_y,
            surface_y: f64::from(POND.floor_y) + SURFACE_OFFSET,
            kind: ColumnKind::Pond,
        };
    }

    let height = if !is_flattened_area(xf, zf) {
        quantize_hill_height(hill_noise(xf, zf, dist))
    } else {
        0
    };

    let kind = if is_path_area(xf, zf) {
        ColumnKind::Path
    } else {
        ColumnKind::Grass
    };

    TerrainColumn {
        height,
        surface_y: f64::from(height) + SURFACE_OFFSET,
        kind,
    }
}

pub fn get_terrain_surface_y(x: f64, z: f64) -> f64 {
    let rx = js_math_round(x) as i32;
    let rz = js_math_round(z) as i32;
    sample_column(rx, rz).surface_y
}

pub const MAX_MOVEMENT_DELTA: f64 = 1_000.0;
pub const MAX_MOVEMENT_STEPS: usize = 10_000;

pub fn is_block_exposed(x: i32, y: i32, z: i32) -> bool {
    let here = sample_column(x, z);
    if y > here.height {
        return true;
    }

    for (nx, nz) in [
        (x.saturating_add(1), z),
        (x.saturating_sub(1), z),
        (x, z.saturating_add(1)),
        (x, z.saturating_sub(1)),
    ] {
        if sample_column(nx, nz).height <= y {
            return true;
        }
    }

    y <= -1 && !is_inside_island(f64::from(x), f64::from(z.saturating_add(1)))
}

pub fn can_plant_tree_at(x: i32, z: i32) -> bool {
    let column = sample_column(x, z);
    if column.kind != ColumnKind::Grass {
        return false;
    }
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let nx = x.saturating_add(dx);
        let nz = z.saturating_add(dz);
        if sample_column(nx, nz).kind != ColumnKind::Grass {
            return false;
        }
        if is_flattened_area(f64::from(nx), f64::from(nz)) {
            return false;
        }
    }
    true
}

pub fn chunk_coordinate_for(value: f64) -> i32 {
    (value / CHUNK_SIZE).floor() as i32
}

pub fn chunk_key(cx: i32, cz: i32) -> String {
    format!("{cx},{cz}")
}

pub fn depenetrate(x: f64, z: f64, radius: f64) -> Point2D {
    let mut resolved_x = x;
    let mut resolved_z = z;

    for b in COLLISION_BOXES.iter() {
        if resolved_x + radius <= b.min_x
            || resolved_x - radius >= b.max_x
            || resolved_z + radius <= b.min_z
            || resolved_z - radius >= b.max_z
        {
            continue;
        }
        if is_inside_doorway(b, resolved_x, resolved_z) {
            continue;
        }

        let dist_west = (resolved_x + radius - b.min_x).abs();
        let dist_east = (b.max_x - (resolved_x - radius)).abs();
        let dist_north = (resolved_z + radius - b.min_z).abs();
        let dist_south = (b.max_z - (resolved_z - radius)).abs();

        let min_dist = dist_west.min(dist_east).min(dist_north).min(dist_south);

        if min_dist == dist_west {
            resolved_x = b.min_x - radius - 0.05;
        } else if min_dist == dist_east {
            resolved_x = b.max_x + radius + 0.05;
        } else if min_dist == dist_north {
            resolved_z = b.min_z - radius - 0.05;
        } else {
            resolved_z = b.max_z + radius + 0.05;
        }
    }

    Point2D {
        x: resolved_x,
        z: resolved_z,
    }
}

pub fn resolve_movement(
    from_x: f64,
    from_z: f64,
    delta_x: f64,
    delta_z: f64,
    radius: f64,
) -> Point2D {
    let freed = depenetrate(from_x, from_z, radius);
    let mut x = freed.x;
    let mut z = freed.z;

    let distance = delta_x.hypot(delta_z);
    if !from_x.is_finite()
        || !from_z.is_finite()
        || !delta_x.is_finite()
        || !delta_z.is_finite()
        || !radius.is_finite()
        || !distance.is_finite()
    {
        return Point2D { x, z };
    }

    let steps_f = (distance / 0.18).ceil().max(1.0);
    let steps = if steps_f >= MAX_MOVEMENT_STEPS as f64 {
        MAX_MOVEMENT_STEPS
    } else {
        steps_f as usize
    };
    let step_x = delta_x / (steps as f64);
    let step_z = delta_z / (steps as f64);
    for _ in 0..steps {
        if !collides_at(x + step_x, z, radius) {
            x += step_x;
        }
        if !collides_at(x, z + step_z, radius) {
            z += step_z;
        }
    }

    Point2D { x, z }
}
