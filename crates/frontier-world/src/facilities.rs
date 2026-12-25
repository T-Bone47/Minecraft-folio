use crate::car::spawn_voxel_f1_chassis;
use crate::textures::MaterialPalette;
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use frontier_core::terrain::COLLISION_BOXES;
use frontier_core::world_bridge::{ActiveFacilityKind, StationPromptPayload};
use frontier_data::facilities::{CollisionBox, DoorwayAxis, FACILITIES};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

#[derive(Component, Debug, Clone)]
pub struct CampusFacilityMarker {
    pub id: String,
    pub kind: ActiveFacilityKind,
}

#[derive(Component)]
pub struct SpinningTurbine(pub f32);

#[derive(Component)]
pub struct ScanningDish(pub f32);

#[derive(Component)]
pub struct FlashingBeacon;

#[derive(Component)]
pub struct GgTraceDot;

#[derive(Component)]
pub struct HoloCoreSpinner;

#[derive(Component)]
pub struct KickableBall {
    pub kicking: bool,
    pub elapsed: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColliderSegment {
    pub center: Vec3,
    pub half_extents: Vec3,
}

fn merge_intervals(mut intervals: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    intervals.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut merged: Vec<(f32, f32)> = Vec::with_capacity(intervals.len());
    for (s, e) in intervals {
        if e <= s {
            continue;
        }
        if let Some(last) = merged.last_mut()
            && s <= last.1 + 1e-4
        {
            last.1 = last.1.max(e);
            continue;
        }
        merged.push((s, e));
    }
    merged
}

/// Splits a canonical `CollisionBox` into solid Rapier collider segments while carving out any
/// declared `doorways` (sorted and merged to prevent overlapping segments from plugging openings)
/// so physical colliders match `frontier_core::terrain::collides_at` 1:1.
pub fn collider_segments_from_box(cbox: &CollisionBox) -> Vec<ColliderSegment> {
    let min_x = cbox.min_x as f32;
    let max_x = cbox.max_x as f32;
    let min_z = cbox.min_z as f32;
    let max_z = cbox.max_z as f32;
    let wall_y = 2.5_f32;
    let half_y = 2.0_f32;

    let Some(doorways) = cbox.doorways.as_ref().filter(|d| !d.is_empty()) else {
        return vec![ColliderSegment {
            center: Vec3::new((min_x + max_x) * 0.5, wall_y, (min_z + max_z) * 0.5),
            half_extents: Vec3::new((max_x - min_x) * 0.5, half_y, (max_z - min_z) * 0.5),
        }];
    };

    let z_gaps: Vec<(f32, f32)> = doorways
        .iter()
        .filter(|d| d.axis == DoorwayAxis::Z)
        .map(|d| {
            (
                (d.from as f32).clamp(min_z, max_z),
                (d.to as f32).clamp(min_z, max_z),
            )
        })
        .collect();
    let x_gaps: Vec<(f32, f32)> = doorways
        .iter()
        .filter(|d| d.axis == DoorwayAxis::X)
        .map(|d| {
            (
                (d.from as f32).clamp(min_x, max_x),
                (d.to as f32).clamp(min_x, max_x),
            )
        })
        .collect();

    let mut out = Vec::new();
    if !z_gaps.is_empty() {
        let mut cursor = min_z;
        for (gap_start, gap_end) in merge_intervals(z_gaps) {
            if gap_start > cursor + 0.05 {
                out.push(ColliderSegment {
                    center: Vec3::new((min_x + max_x) * 0.5, wall_y, (cursor + gap_start) * 0.5),
                    half_extents: Vec3::new(
                        (max_x - min_x) * 0.5,
                        half_y,
                        (gap_start - cursor) * 0.5,
                    ),
                });
            }
            cursor = cursor.max(gap_end);
        }
        if max_z > cursor + 0.05 {
            out.push(ColliderSegment {
                center: Vec3::new((min_x + max_x) * 0.5, wall_y, (cursor + max_z) * 0.5),
                half_extents: Vec3::new((max_x - min_x) * 0.5, half_y, (max_z - cursor) * 0.5),
            });
        }
    } else if !x_gaps.is_empty() {
        let mut cursor = min_x;
        for (gap_start, gap_end) in merge_intervals(x_gaps) {
            if gap_start > cursor + 0.05 {
                out.push(ColliderSegment {
                    center: Vec3::new((cursor + gap_start) * 0.5, wall_y, (min_z + max_z) * 0.5),
                    half_extents: Vec3::new(
                        (gap_start - cursor) * 0.5,
                        half_y,
                        (max_z - min_z) * 0.5,
                    ),
                });
            }
            cursor = cursor.max(gap_end);
        }
        if max_x > cursor + 0.05 {
            out.push(ColliderSegment {
                center: Vec3::new((cursor + max_x) * 0.5, wall_y, (min_z + max_z) * 0.5),
                half_extents: Vec3::new((max_x - cursor) * 0.5, half_y, (max_z - min_z) * 0.5),
            });
        }
    }
    out
}

pub fn facility_collider_specs() -> Vec<ColliderSegment> {
    COLLISION_BOXES
        .iter()
        .flat_map(collider_segments_from_box)
        .collect()
}

#[derive(Debug, Clone)]
pub struct StationSpec {
    pub facility: ActiveFacilityKind,
    pub position: Vec3,
    pub center: Vec3,
    pub radius: f32,
}

#[derive(Resource, Debug, Default, Clone)]
pub struct CampusStations {
    pub stations: Vec<StationSpec>,
}

impl CampusStations {
    pub fn from_canonical() -> Self {
        let stations = FACILITIES
            .iter()
            .filter_map(|fac| {
                let kind = ActiveFacilityKind::from_id(&fac.id)?;
                Some(StationSpec {
                    facility: kind,
                    position: Vec3::new(
                        fac.approach_position[0] as f32,
                        fac.approach_position[1] as f32,
                        fac.approach_position[2] as f32,
                    ),
                    center: Vec3::new(
                        fac.coordinates[0] as f32,
                        fac.coordinates[1] as f32,
                        fac.coordinates[2] as f32,
                    ),
                    radius: 7.5,
                })
            })
            .collect();
        Self { stations }
    }

    pub fn nearest_prompt(&self, player_x: f64, player_z: f64) -> Option<StationPromptPayload> {
        let mut best: Option<(f64, ActiveFacilityKind, bool)> = None;
        for st in &self.stations {
            let d_approach =
                (player_x - f64::from(st.position.x)).hypot(player_z - f64::from(st.position.z));
            let d_center =
                (player_x - f64::from(st.center.x)).hypot(player_z - f64::from(st.center.z));
            let dist = d_approach.min(d_center);
            let in_range = dist <= f64::from(st.radius);
            if in_range && best.is_none_or(|(bd, _, _)| dist < bd) {
                best = Some((dist, st.facility, true));
            }
        }
        best.map(|(d, kind, in_range)| StationPromptPayload::from_facility(kind, d, in_range))
    }
}

fn spawn_box(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    pos: [f32; 3],
    size: [f32; 3],
) {
    parent.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(mat),
        Transform::from_xyz(pos[0], pos[1], pos[2]).with_scale(Vec3::from_array(size)),
    ));
}

fn spawn_facility_walls(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    id: &str,
    height: f32,
) {
    let Some(fac) = FACILITIES.iter().find(|f| f.id == id) else {
        return;
    };
    let origin_x = fac.coordinates[0] as f32;
    let origin_z = fac.coordinates[2] as f32;
    for w in &fac.collision {
        let sx = (w.max_x - w.min_x) as f32;
        let sz = (w.max_z - w.min_z) as f32;
        let cx = ((w.min_x + w.max_x) * 0.5) as f32 - origin_x;
        let cz = ((w.min_z + w.max_z) * 0.5) as f32 - origin_z;
        spawn_box(
            parent,
            cube,
            mat.clone(),
            [cx, 0.5 + height * 0.5, cz],
            [sx, height, sz],
        );
    }
}

pub fn spawn_rapier_world_colliders(commands: &mut Commands) {
    for seg in facility_collider_specs() {
        commands.spawn((
            RigidBody::Fixed,
            Collider::cuboid(seg.half_extents.x, seg.half_extents.y, seg.half_extents.z),
            Transform::from_translation(seg.center),
        ));
    }
    // Ground floor static plane slab
    commands.spawn((
        RigidBody::Fixed,
        Collider::cuboid(55.0, 0.25, 55.0),
        Transform::from_xyz(0.0, 0.25, 0.0),
    ));
}

pub fn spawn_all_facilities(
    parent: &mut ChildSpawnerCommands,
    cube: Handle<Mesh>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    palette: &mut MaterialPalette,
) {
    // Shared materials
    let brushed = palette.get("chrome_brushed");
    let polished = palette.get("chrome_polished");
    let graphite = palette.get("chrome_graphite");
    let carbon = palette.get("chrome_carbon");
    let floor = palette.get("chrome_floor");
    let glass = palette.get("chrome_glass");
    let light = palette.get("chrome_light");
    let red = palette.get("chrome_red");
    let monitor = palette.get("monitor_screen");
    let tire = palette.get("tire_black");
    let white = palette.get("white_matte");
    let accent_red = palette.get("accent_red");
    let accent_cyan = palette.get("accent_cyan");
    let accent_emerald = palette.get("accent_emerald");
    let accent_amber = palette.get("accent_amber");
    let accent_blue = palette.get("accent_blue");
    let accent_purple = palette.get("accent_purple");

    for fac in FACILITIES.iter() {
        let Some(kind) = ActiveFacilityKind::from_id(&fac.id) else {
            continue;
        };
        let pos = Vec3::new(
            fac.coordinates[0] as f32,
            fac.coordinates[1] as f32,
            fac.coordinates[2] as f32,
        );

        let sign_title = match kind {
            ActiveFacilityKind::Garage => "RACE ENGINEERING GARAGE",
            ActiveFacilityKind::Telemetry => "TELEMETRY TOWER",
            ActiveFacilityKind::Simulation => "SIMULATION LAB",
            ActiveFacilityKind::Operations => "TEAM OPERATIONS HQ",
            ActiveFacilityKind::AiMl => "EA FC & AI LAB",
            ActiveFacilityKind::Hq => "ENGINEERING HQ",
            ActiveFacilityKind::Collaboration => "FRONTIER HANDOFF",
        };
        let sign_mat = palette.sign_material(sign_title, &fac.code, images, materials);

        parent
            .spawn((
                CampusFacilityMarker {
                    id: fac.id.clone(),
                    kind,
                },
                Transform::from_translation(pos),
                Visibility::default(),
            ))
            .with_children(|g| match kind {
                ActiveFacilityKind::Garage => {
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 0.28, 0.0],
                        [14.0, 0.5, 16.0],
                    );
                    spawn_box(g, &cube, white.clone(), [0.0, 0.55, 0.0], [1.0, 0.02, 13.0]);
                    spawn_box(g, &cube, red.clone(), [0.0, 0.56, 0.0], [3.2, 0.02, 5.2]);
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 2.5, -7.5],
                        [14.0, 5.0, 1.0],
                    );
                    for sx in [-6.5_f32, 6.5] {
                        spawn_box(g, &cube, brushed.clone(), [sx, 1.0, 0.0], [1.0, 2.0, 16.0]);
                        spawn_box(g, &cube, glass.clone(), [sx, 2.75, 0.0], [0.8, 1.5, 14.0]);
                        spawn_box(g, &cube, brushed.clone(), [sx, 4.25, 0.0], [1.0, 1.5, 16.0]);
                    }
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 5.2, 0.0],
                        [15.0, 0.6, 17.0],
                    );
                    for sx in [-3.0_f32, 3.0] {
                        for sz in [-4.0_f32, 0.0, 4.0] {
                            spawn_box(g, &cube, light.clone(), [sx, 4.5, sz], [2.8, 0.12, 1.1]);
                        }
                    }
                    spawn_box(g, &cube, sign_mat.clone(), [0.0, 4.2, 7.8], [7.2, 1.2, 0.3]);
                    // Strategy workstation + 4 monitors
                    spawn_box(
                        g,
                        &cube,
                        graphite.clone(),
                        [0.0, 1.3, -6.2],
                        [8.0, 0.2, 1.6],
                    );
                    for mx in [-2.5_f32, -0.8, 0.8, 2.5] {
                        spawn_box(g, &cube, brushed.clone(), [mx, 1.9, -6.1], [1.3, 0.8, 0.12]);
                        spawn_box(
                            g,
                            &cube,
                            monitor.clone(),
                            [mx, 1.9, -6.02],
                            [1.15, 0.68, 0.04],
                        );
                    }
                    // Tyre racks & trolley
                    spawn_box(
                        g,
                        &cube,
                        graphite.clone(),
                        [-5.0, 1.7, -1.5],
                        [1.2, 2.4, 4.4],
                    );
                    for (i, tz) in [-1.2_f32, 0.0, 1.2].iter().enumerate() {
                        spawn_box(
                            g,
                            &cube,
                            tire.clone(),
                            [-5.0, 1.1 + i as f32 * 0.75, -1.5 + tz],
                            [0.9, 0.65, 0.9],
                        );
                        spawn_box(
                            g,
                            &cube,
                            red.clone(),
                            [-5.0, 1.1 + i as f32 * 0.75, -1.5 + tz],
                            [0.92, 0.25, 0.92],
                        );
                    }
                    spawn_box(g, &cube, brushed.clone(), [5.2, 1.4, -1.5], [1.1, 1.8, 2.6]);
                    // Display Voxel F1 Car
                    g.spawn((Transform::from_xyz(0.0, 0.58, 0.0), Visibility::default()))
                        .with_children(|car| {
                            spawn_voxel_f1_chassis(car, &cube, palette);
                        });
                    // Interactive terminals
                    for tx in [-3.2_f32, 3.2] {
                        spawn_box(g, &cube, brushed.clone(), [tx, 1.0, 2.5], [0.8, 1.0, 0.8]);
                        spawn_box(g, &cube, monitor.clone(), [tx, 1.7, 2.5], [0.9, 0.6, 0.2]);
                        spawn_box(
                            g,
                            &cube,
                            if tx < 0.0 {
                                accent_amber.clone()
                            } else {
                                light.clone()
                            },
                            [tx, 2.1, 2.5],
                            [0.25, 0.25, 0.25],
                        );
                    }
                }
                ActiveFacilityKind::Telemetry => {
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 0.28, 0.0],
                        [10.0, 0.5, 10.0],
                    );
                    spawn_facility_walls(g, &cube, brushed.clone(), "telemetry", 4.0);
                    spawn_box(g, &cube, brushed.clone(), [0.0, 4.75, 0.0], [9.2, 0.5, 9.2]);
                    for sx in [-2.8_f32, 2.8] {
                        for sz in [-2.8_f32, 2.8] {
                            spawn_box(g, &cube, brushed.clone(), [sx, 6.75, sz], [1.0, 3.5, 1.0]);
                        }
                    }
                    spawn_box(g, &cube, glass.clone(), [0.0, 6.75, 2.85], [4.8, 2.6, 0.2]);
                    spawn_box(g, &cube, glass.clone(), [0.0, 6.75, -2.85], [4.8, 2.6, 0.2]);
                    spawn_box(
                        g,
                        &cube,
                        monitor.clone(),
                        [0.0, 2.5, -2.9],
                        [4.2, 1.8, 0.12],
                    );
                    spawn_box(
                        g,
                        &cube,
                        monitor.clone(),
                        [0.0, 6.75, 2.5],
                        [4.2, 1.8, 0.12],
                    );
                    spawn_box(g, &cube, brushed.clone(), [0.0, 8.75, 0.0], [7.4, 0.5, 7.4]);
                    for sx in [-3.0_f32, 3.0] {
                        for sz in [-3.0_f32, 3.0] {
                            spawn_box(g, &cube, light.clone(), [sx, 9.3, sz], [0.6, 0.6, 0.6]);
                        }
                    }
                    // High-altitude mast + flashing beacon
                    spawn_box(g, &cube, brushed.clone(), [0.0, 11.0, 0.0], [0.8, 4.0, 0.8]);
                    spawn_box(g, &cube, brushed.clone(), [0.0, 14.0, 0.0], [0.4, 2.5, 0.4]);
                    g.spawn((
                        FlashingBeacon,
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(accent_red.clone()),
                        Transform::from_xyz(0.0, 15.5, 0.0).with_scale(Vec3::splat(0.6)),
                    ));
                    // 4 scanning satellite dishes
                    g.spawn((
                        ScanningDish(0.4),
                        Transform::default(),
                        Visibility::default(),
                    ))
                    .with_children(|dishes| {
                        for (dx, dz, ry) in [
                            (2.5_f32, 2.5_f32, 0.6_f32),
                            (-2.5, 2.5, -0.6),
                            (-2.5, -2.5, -2.2),
                            (2.5, -2.5, 2.2),
                        ] {
                            dishes.spawn((
                                Mesh3d(cube.clone()),
                                MeshMaterial3d(accent_blue.clone()),
                                Transform::from_xyz(dx, 9.5, dz)
                                    .with_rotation(Quat::from_euler(EulerRot::YXZ, ry, 0.3, 0.0))
                                    .with_scale(Vec3::new(1.2, 1.2, 0.3)),
                            ));
                        }
                    });
                    spawn_box(
                        g,
                        &cube,
                        sign_mat.clone(),
                        [0.0, 3.85, 4.4],
                        [5.2, 1.0, 0.2],
                    );
                    spawn_box(g, &cube, brushed.clone(), [0.0, 0.5, 5.8], [0.9, 1.0, 0.9]);
                    spawn_box(g, &cube, monitor.clone(), [0.0, 1.2, 5.8], [1.0, 0.65, 0.2]);
                }
                ActiveFacilityKind::Simulation => {
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 0.28, 0.0],
                        [12.0, 0.5, 10.0],
                    );
                    spawn_facility_walls(g, &cube, brushed.clone(), "simulation", 4.0);
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 4.75, 0.0],
                        [12.0, 0.5, 10.0],
                    );
                    spawn_box(g, &cube, graphite.clone(), [0.0, 5.5, 0.0], [4.0, 1.4, 4.0]);
                    g.spawn((
                        SpinningTurbine(3.5),
                        Transform::from_xyz(0.0, 5.5, 2.04),
                        Visibility::default(),
                    ))
                    .with_children(|t| {
                        spawn_box(
                            t,
                            &cube,
                            accent_emerald.clone(),
                            [0.0, 0.0, 0.0],
                            [2.8, 0.3, 0.1],
                        );
                        spawn_box(
                            t,
                            &cube,
                            accent_emerald.clone(),
                            [0.0, 0.0, 0.0],
                            [0.3, 2.8, 0.1],
                        );
                    });
                    // G-G Friction circle display
                    spawn_box(g, &cube, carbon.clone(), [0.0, 2.6, -2.9], [5.2, 1.8, 0.12]);
                    spawn_box(
                        g,
                        &cube,
                        accent_emerald.clone(),
                        [0.0, 2.6, -2.82],
                        [1.7, 0.06, 0.04],
                    );
                    spawn_box(
                        g,
                        &cube,
                        accent_emerald.clone(),
                        [0.0, 2.6, -2.82],
                        [0.06, 1.5, 0.04],
                    );
                    g.spawn((
                        GgTraceDot,
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(accent_amber.clone()),
                        Transform::from_xyz(0.2, 2.8, -2.79)
                            .with_scale(Vec3::new(0.14, 0.14, 0.06)),
                    ));
                    spawn_box(
                        g,
                        &cube,
                        sign_mat.clone(),
                        [0.0, 3.85, 5.2],
                        [6.0, 1.0, 0.2],
                    );
                    for tx in [-2.5_f32, 2.5] {
                        spawn_box(g, &cube, brushed.clone(), [tx, 0.5, 6.6], [0.9, 1.0, 0.9]);
                        spawn_box(g, &cube, monitor.clone(), [tx, 1.2, 6.6], [1.0, 0.65, 0.2]);
                    }
                }
                ActiveFacilityKind::Operations => {
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 0.28, 0.0],
                        [12.0, 0.5, 10.0],
                    );
                    spawn_facility_walls(g, &cube, brushed.clone(), "operations", 3.3);
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 4.0, 0.0],
                        [12.0, 0.5, 10.0],
                    );
                    spawn_box(g, &cube, brushed.clone(), [0.0, 5.5, -0.5], [9.0, 2.6, 7.0]);
                    spawn_box(g, &cube, glass.clone(), [0.0, 5.5, 3.05], [7.5, 1.8, 0.2]);
                    spawn_box(
                        g,
                        &cube,
                        accent_blue.clone(),
                        [-2.2, 5.5, 3.18],
                        [2.0, 1.2, 0.06],
                    );
                    spawn_box(
                        g,
                        &cube,
                        accent_amber.clone(),
                        [0.0, 5.5, 3.18],
                        [2.0, 1.2, 0.06],
                    );
                    spawn_box(
                        g,
                        &cube,
                        accent_emerald.clone(),
                        [2.2, 5.5, 3.18],
                        [2.0, 1.2, 0.06],
                    );
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 7.0, -0.5],
                        [10.0, 0.5, 8.0],
                    );
                    spawn_box(g, &cube, brushed.clone(), [0.0, 8.2, -0.5], [0.6, 1.8, 0.6]);
                    g.spawn((
                        SpinningTurbine(1.4),
                        Transform::from_xyz(0.0, 9.3, -0.5),
                        Visibility::default(),
                    ))
                    .with_children(|r| {
                        spawn_box(
                            r,
                            &cube,
                            accent_amber.clone(),
                            [0.0, 0.0, 0.0],
                            [2.0, 1.4, 0.3],
                        );
                        spawn_box(r, &cube, white.clone(), [0.0, 0.2, 0.5], [0.2, 0.2, 0.8]);
                    });
                    spawn_box(
                        g,
                        &cube,
                        sign_mat.clone(),
                        [0.0, 3.2, -4.15],
                        [6.2, 1.0, 0.2],
                    );
                }
                ActiveFacilityKind::AiMl => {
                    // Regulation football pitch with mowing stripes
                    let p_light = palette.get("pitch_grass_light");
                    let p_dark = palette.get("pitch_grass_dark");
                    let p_line = palette.get("pitch_line");
                    let football_mat = palette.get("football_leather");
                    let led_mat = palette.get("eafc_led_ribbon");
                    let card_mat = palette.get("eafc_gold_card");

                    for (i, offset) in [-4.0_f32, -2.0, 0.0, 2.0, 4.0].iter().enumerate() {
                        spawn_box(
                            g,
                            &cube,
                            if i % 2 == 0 {
                                p_light.clone()
                            } else {
                                p_dark.clone()
                            },
                            [0.0, 0.53, -6.0 + offset],
                            [14.0, 0.06, 1.8],
                        );
                    }
                    spawn_box(
                        g,
                        &cube,
                        p_line.clone(),
                        [0.0, 0.57, -1.1],
                        [14.1, 0.02, 0.12],
                    );
                    spawn_box(
                        g,
                        &cube,
                        p_line.clone(),
                        [0.0, 0.57, -10.9],
                        [14.1, 0.02, 0.12],
                    );
                    spawn_box(
                        g,
                        &cube,
                        p_line.clone(),
                        [-7.0, 0.57, -6.0],
                        [0.12, 0.02, 9.9],
                    );
                    spawn_box(
                        g,
                        &cube,
                        p_line.clone(),
                        [7.0, 0.57, -6.0],
                        [0.12, 0.02, 9.9],
                    );
                    spawn_box(g, &cube, led_mat, [0.0, 0.9, -11.1], [13.8, 0.7, 0.15]);
                    // Goalpost
                    spawn_box(
                        g,
                        &cube,
                        white.clone(),
                        [-2.2, 1.75, -2.0],
                        [0.18, 2.5, 0.18],
                    );
                    spawn_box(
                        g,
                        &cube,
                        white.clone(),
                        [2.2, 1.75, -2.0],
                        [0.18, 2.5, 0.18],
                    );
                    spawn_box(
                        g,
                        &cube,
                        white.clone(),
                        [0.0, 2.95, -2.0],
                        [4.58, 0.18, 0.18],
                    );
                    // Match ball
                    g.spawn((
                        KickableBall {
                            kicking: false,
                            elapsed: 0.0,
                        },
                        Mesh3d(meshes.add(Sphere::new(0.32))),
                        MeshMaterial3d(football_mat),
                        Transform::from_xyz(0.0, 0.88, -6.0),
                    ));
                    // Floodlight towers
                    for fx in [-7.5_f32, 7.5] {
                        spawn_box(g, &cube, graphite.clone(), [fx, 3.2, -2.0], [0.4, 6.4, 0.4]);
                        spawn_box(g, &cube, light.clone(), [fx, 6.5, -2.0], [1.8, 1.2, 0.4]);
                    }
                    // Stadium Jumbotron EA FC Gold Card
                    spawn_box(
                        g,
                        &cube,
                        graphite.clone(),
                        [-8.7, 4.2, 3.0],
                        [3.2, 4.6, 0.6],
                    );
                    spawn_box(g, &cube, card_mat, [-8.7, 4.2, 2.66], [2.8, 4.2, 0.05]);
                    // Main AI lab building
                    spawn_box(g, &cube, floor.clone(), [0.0, 0.28, 0.0], [16.0, 0.5, 10.0]);
                    spawn_facility_walls(g, &cube, brushed.clone(), "aiml", 3.8);
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 4.4, 0.0],
                        [16.0, 0.3, 10.0],
                    );
                    spawn_box(g, &cube, brushed.clone(), [0.0, 5.4, 1.0], [6.0, 1.8, 5.0]);
                    spawn_box(
                        g,
                        &cube,
                        sign_mat.clone(),
                        [0.0, 3.75, -4.15],
                        [6.8, 1.0, 0.2],
                    );
                    spawn_box(
                        g,
                        &cube,
                        accent_emerald.clone(),
                        [0.0, 1.75, 4.0],
                        [0.3, 0.3, 0.3],
                    );
                }
                ActiveFacilityKind::Hq => {
                    spawn_box(g, &cube, floor.clone(), [0.0, 0.28, 1.0], [14.0, 0.5, 14.0]);
                    spawn_facility_walls(g, &cube, brushed.clone(), "hq", 3.9);
                    spawn_box(
                        g,
                        &cube,
                        graphite.clone(),
                        [0.0, 4.5, 1.0],
                        [12.8, 0.3, 12.8],
                    );
                    spawn_box(
                        g,
                        &cube,
                        polished.clone(),
                        [7.0, 4.25, 1.0],
                        [3.0, 0.2, 6.5],
                    );
                    spawn_box(g, &cube, red.clone(), [8.45, 4.14, 1.0], [0.08, 0.08, 6.3]);
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 5.8, -1.0],
                        [10.0, 2.6, 8.0],
                    );
                    spawn_box(g, &cube, glass.clone(), [0.0, 5.8, 3.05], [8.0, 1.8, 0.2]);
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 7.3, -1.0],
                        [11.0, 0.5, 9.0],
                    );
                    spawn_box(
                        g,
                        &cube,
                        sign_mat.clone(),
                        [6.2, 3.65, 1.0],
                        [0.2, 1.1, 6.5],
                    );
                    // 3 timeline panels inside foyer
                    for (tz, mat) in [
                        (-1.8_f32, &accent_red),
                        (1.0, &accent_cyan),
                        (3.8, &accent_emerald),
                    ] {
                        spawn_box(g, &cube, mat.clone(), [-4.94, 2.6, tz], [0.08, 1.6, 2.3]);
                    }
                    // Contact terminal
                    spawn_box(g, &cube, brushed.clone(), [3.3, 1.0, 1.0], [0.9, 1.0, 0.9]);
                    spawn_box(g, &cube, monitor.clone(), [3.3, 1.7, 1.0], [0.2, 0.65, 1.0]);
                }
                ActiveFacilityKind::Collaboration => {
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 0.25, 0.0],
                        [12.4, 0.5, 12.4],
                    );
                    spawn_box(
                        g,
                        &cube,
                        graphite.clone(),
                        [0.0, 0.56, 0.0],
                        [11.4, 0.14, 11.4],
                    );
                    spawn_facility_walls(g, &cube, brushed.clone(), "collaboration", 4.2);
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 4.55, 0.0],
                        [12.4, 0.4, 12.4],
                    );
                    for lx in [-3.0_f32, 0.0, 3.0] {
                        spawn_box(g, &cube, light.clone(), [lx, 4.3, 0.0], [1.6, 0.08, 8.0]);
                    }
                    spawn_box(g, &cube, glass.clone(), [0.0, 2.3, 4.05], [7.2, 2.6, 0.12]);
                    spawn_box(
                        g,
                        &cube,
                        sign_mat.clone(),
                        [0.0, 4.05, 4.7],
                        [6.4, 0.9, 0.16],
                    );
                    // Collaboration chrome table
                    spawn_box(
                        g,
                        &cube,
                        brushed.clone(),
                        [0.0, 1.0, -1.3],
                        [3.8, 0.16, 1.5],
                    );
                    for (kx, kz, mat) in [
                        (-4.0_f32, -5.0_f32, &accent_amber),
                        (-2.0, -5.0, &accent_cyan),
                        (0.0, -5.0, &accent_emerald),
                        (2.0, -5.0, &accent_blue),
                        (4.0, -5.0, &accent_purple),
                        (-4.0, 1.0, &accent_red),
                        (4.0, 1.0, &accent_amber),
                    ] {
                        spawn_box(
                            g,
                            &cube,
                            graphite.clone(),
                            [kx, 0.62, kz],
                            [0.95, 1.24, 0.55],
                        );
                        spawn_box(
                            g,
                            &cube,
                            mat.clone(),
                            [kx, 1.35, kz + 0.28],
                            [0.78, 0.5, 0.06],
                        );
                    }
                }
            });
    }

    // Central Plaza obelisk & compass landmark at (0, 0, 0)
    parent
        .spawn((Transform::from_xyz(0.0, 0.0, 0.0), Visibility::default()))
        .with_children(|p| {
            spawn_box(
                p,
                &cube,
                graphite.clone(),
                [0.0, 0.25, 0.0],
                [3.0, 0.5, 3.0],
            );
            spawn_box(p, &cube, carbon.clone(), [0.0, 0.75, 0.0], [2.2, 0.5, 2.2]);
            spawn_box(
                p,
                &cube,
                polished.clone(),
                [0.0, 2.75, 0.0],
                [1.2, 3.5, 1.2],
            );
            spawn_box(
                p,
                &cube,
                accent_red.clone(),
                [0.0, 2.75, 0.61],
                [0.3, 2.8, 0.04],
            );
            spawn_box(
                p,
                &cube,
                accent_red.clone(),
                [0.0, 2.75, -0.61],
                [0.3, 2.8, 0.04],
            );
            spawn_box(
                p,
                &cube,
                accent_red.clone(),
                [0.61, 2.75, 0.0],
                [0.04, 2.8, 0.3],
            );
            spawn_box(
                p,
                &cube,
                accent_emerald.clone(),
                [-0.61, 2.75, 0.0],
                [0.04, 2.8, 0.3],
            );
            p.spawn((
                Mesh3d(meshes.add(Cone::new(0.85, 1.2))),
                MeshMaterial3d(graphite.clone()),
                Transform::from_xyz(0.0, 4.95, 0.0),
            ));
            spawn_box(
                p,
                &cube,
                accent_red.clone(),
                [0.0, 5.75, 0.0],
                [0.3, 0.3, 0.3],
            );
            // Welcome Kiosk pedestal
            spawn_box(
                p,
                &cube,
                graphite.clone(),
                [0.0, 0.5, -2.2],
                [0.8, 1.0, 0.8],
            );
            spawn_box(
                p,
                &cube,
                accent_blue.clone(),
                [0.0, 1.15, -2.2],
                [0.8, 0.5, 0.12],
            );
            // 4-way signpost
            spawn_box(
                p,
                &cube,
                graphite.clone(),
                [0.0, 1.25, 1.8],
                [0.2, 2.5, 0.2],
            );
            spawn_box(
                p,
                &cube,
                accent_red.clone(),
                [0.0, 2.2, 1.95],
                [1.5, 0.3, 0.08],
            );
            spawn_box(
                p,
                &cube,
                accent_emerald.clone(),
                [0.15, 1.4, 1.8],
                [0.08, 0.3, 1.4],
            );
        });

    // RoleForge Kiosk (4, 0, -4)
    parent
        .spawn((
            Transform::from_xyz(4.0, 0.0, -4.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_4)),
            Visibility::default(),
        ))
        .with_children(|k| {
            spawn_box(k, &cube, carbon.clone(), [0.0, 0.4, 0.0], [1.2, 0.8, 0.8]);
            spawn_box(k, &cube, graphite.clone(), [0.0, 1.2, 0.0], [1.0, 1.0, 0.2]);
            spawn_box(
                k,
                &cube,
                accent_cyan.clone(),
                [0.0, 1.25, 0.12],
                [0.9, 0.7, 0.04],
            );
            spawn_box(
                k,
                &cube,
                accent_cyan.clone(),
                [0.0, 1.85, 0.0],
                [1.1, 0.2, 0.1],
            );
        });

    // Defense Arena Kiosk (-4, 0, -4)
    parent
        .spawn((
            Transform::from_xyz(-4.0, 0.0, -4.0).with_rotation(Quat::from_rotation_y(FRAC_PI_4)),
            Visibility::default(),
        ))
        .with_children(|k| {
            spawn_box(k, &cube, carbon.clone(), [0.0, 0.4, 0.0], [1.2, 0.8, 0.8]);
            spawn_box(k, &cube, graphite.clone(), [0.0, 1.2, 0.0], [1.0, 1.0, 0.2]);
            spawn_box(
                k,
                &cube,
                accent_red.clone(),
                [0.0, 1.25, 0.12],
                [0.9, 0.7, 0.04],
            );
            spawn_box(
                k,
                &cube,
                accent_red.clone(),
                [0.0, 1.85, 0.0],
                [1.1, 0.2, 0.1],
            );
        });

    // Multiverse Project Launch Bay (0, 0, -32)
    parent
        .spawn((Transform::from_xyz(0.0, 0.0, -32.0), Visibility::default()))
        .with_children(|b| {
            spawn_box(
                b,
                &cube,
                carbon.clone(),
                [0.0, 0.54, 0.0],
                [18.0, 0.08, 18.0],
            );
            spawn_box(
                b,
                &cube,
                accent_red.clone(),
                [0.0, 0.59, -3.2],
                [0.3, 0.03, 6.0],
            );
            spawn_box(
                b,
                &cube,
                accent_blue.clone(),
                [3.2, 0.59, 0.0],
                [6.0, 0.03, 0.3],
            );
            spawn_box(
                b,
                &cube,
                accent_purple.clone(),
                [0.0, 0.59, 3.2],
                [0.3, 0.03, 6.0],
            );
            spawn_box(
                b,
                &cube,
                accent_emerald.clone(),
                [-3.2, 0.59, 0.0],
                [6.0, 0.03, 0.3],
            );
            for (px, pz) in [
                (-8.5_f32, -8.5_f32),
                (8.5, -8.5),
                (-8.5, 8.5),
                (8.5, 8.5),
                (-8.5, 0.0),
                (8.5, 0.0),
                (0.0, -8.5),
                (0.0, 8.5),
            ] {
                spawn_box(b, &cube, graphite.clone(), [px, 3.0, pz], [0.8, 6.0, 0.8]);
            }
            spawn_box(
                b,
                &cube,
                graphite.clone(),
                [0.0, 6.0, 0.0],
                [18.0, 0.3, 0.5],
            );
            spawn_box(
                b,
                &cube,
                graphite.clone(),
                [0.0, 6.0, 0.0],
                [0.5, 0.3, 18.0],
            );
            // Holographic core
            b.spawn((
                HoloCoreSpinner,
                Mesh3d(cube.clone()),
                MeshMaterial3d(accent_cyan.clone()),
                Transform::from_xyz(0.0, 1.8, 0.0)
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.4, 0.4, 0.4))
                    .with_scale(Vec3::splat(0.7)),
            ));
            // 4 dimensional portal arches
            for (px, pz, ry, mat) in [
                (0.0_f32, -6.5_f32, 0.0_f32, &accent_red),
                (6.5, 0.0, -FRAC_PI_2, &accent_blue),
                (0.0, 6.5, PI, &accent_purple),
                (-6.5, 0.0, FRAC_PI_2, &accent_emerald),
            ] {
                b.spawn((
                    Transform::from_xyz(px, 0.0, pz).with_rotation(Quat::from_rotation_y(ry)),
                    Visibility::default(),
                ))
                .with_children(|portal| {
                    spawn_box(
                        portal,
                        &cube,
                        mat.clone(),
                        [-1.4, 1.8, 0.0],
                        [0.35, 3.6, 0.35],
                    );
                    spawn_box(
                        portal,
                        &cube,
                        mat.clone(),
                        [1.4, 1.8, 0.0],
                        [0.35, 3.6, 0.35],
                    );
                    spawn_box(
                        portal,
                        &cube,
                        mat.clone(),
                        [0.0, 3.6, 0.0],
                        [3.15, 0.35, 0.4],
                    );
                });
            }
        });
}
