use crate::facilities::collider_segments_from_box;
use crate::terrain::MeshBuilder;
use crate::textures::MaterialPalette;
use bevy::prelude::*;
use frontier_core::drive::{TRACK_HALF_WIDTH, TRACK_RADIUS};
use frontier_core::terrain::COLLISION_BOXES;
use std::f64::consts::{FRAC_PI_2, PI};

#[derive(Debug, Clone)]
pub struct CircuitGantrySpec {
    pub index: usize,
    pub position: Vec3,
    pub yaw: f32,
    pub title: &'static str,
    pub subtitle: &'static str,
}

#[derive(Debug, Clone)]
pub struct CircuitBlocks {
    pub road: Vec<[f32; 3]>,
    pub curb_red: Vec<[f32; 3]>,
    pub curb_white: Vec<[f32; 3]>,
    pub gantries: Vec<CircuitGantrySpec>,
}

pub fn build_circuit_blocks() -> CircuitBlocks {
    let mut road = Vec::new();
    let mut curb_red = Vec::new();
    let mut curb_white = Vec::new();

    for x in -49..=49 {
        for z in -49..=49 {
            let xf = f64::from(x);
            let zf = f64::from(z);
            let d = (xf.hypot(zf) - TRACK_RADIUS).abs();
            if d <= TRACK_HALF_WIDTH {
                road.push([x as f32, 0.56, z as f32]);
            } else if d <= TRACK_HALF_WIDTH + 0.8 {
                let sector = (zf.atan2(xf) * 20.0).floor() as i32;
                if sector.rem_euclid(2) == 0 {
                    curb_red.push([x as f32, 0.62, z as f32]);
                } else {
                    curb_white.push([x as f32, 0.62, z as f32]);
                }
            }
        }
    }

    let gantries = (0..4)
        .map(|i| {
            let a = (i as f64) * FRAC_PI_2;
            let x = -TRACK_RADIUS * a.cos();
            let z = TRACK_RADIUS * a.sin();
            let title = match i {
                0 => "FRONTIER / START",
                1 => "SECTOR 1",
                2 => "SECTOR 2",
                _ => "SECTOR 3",
            };
            CircuitGantrySpec {
                index: i,
                position: Vec3::new(x as f32, 0.0, z as f32),
                yaw: a as f32,
                title,
                subtitle: "ENGINEERING CIRCUIT",
            }
        })
        .collect();

    CircuitBlocks {
        road,
        curb_red,
        curb_white,
        gantries,
    }
}

pub fn spawn_circuit(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    palette: &mut MaterialPalette,
) {
    let blocks = build_circuit_blocks();

    for (positions, mat_key) in [
        (&blocks.road, "asphalt"),
        (&blocks.curb_red, "chrome_red"),
        (&blocks.curb_white, "curb_white"),
    ] {
        let mut mb = MeshBuilder::default();
        for p in positions {
            mb.push_box(p[0], p[1], p[2], 0.5, 0.06, 0.5);
        }
        if !mb.is_empty() {
            parent.spawn((
                Mesh3d(meshes.add(mb.build())),
                MeshMaterial3d(palette.get(mat_key)),
                Transform::default(),
            ));
        }
    }

    // Trackside chrome bollards marking the outer perimeter rim
    let bollard_mesh = meshes.add(Cuboid::new(0.32, 0.85, 0.32));
    let bollard_silver = palette.get("chrome_polished");
    let bollard_red = palette.get("chrome_red");
    for i in 0..32 {
        let angle = (i as f64) * (2.0 * PI / 32.0);
        let r = TRACK_RADIUS + TRACK_HALF_WIDTH + 1.35;
        let x = (-r * angle.cos()) as f32;
        let z = (r * angle.sin()) as f32;
        let mat = if i % 2 == 0 {
            bollard_silver.clone()
        } else {
            bollard_red.clone()
        };
        parent.spawn((
            Mesh3d(bollard_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(x, 0.9, z),
        ));
    }

    // Pit-lane wall matching canonical COLLISION_BOXES extra wall (carving doorway z: 6..11)
    let wall_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let wall_mat = palette.get("chrome_brushed");
    let cap_mat = palette.get("chrome_red");
    for cbox in COLLISION_BOXES.iter().filter(|b| b.doorways.is_some()) {
        for seg in collider_segments_from_box(cbox) {
            let size = seg.half_extents * 2.0;
            parent.spawn((
                Mesh3d(wall_mesh.clone()),
                MeshMaterial3d(wall_mat.clone()),
                Transform::from_xyz(seg.center.x, 1.25, seg.center.z)
                    .with_scale(Vec3::new(size.x, 1.5, size.z)),
            ));
            parent.spawn((
                Mesh3d(wall_mesh.clone()),
                MeshMaterial3d(cap_mat.clone()),
                Transform::from_xyz(seg.center.x, 2.08, seg.center.z).with_scale(Vec3::new(
                    size.x + 0.04,
                    0.16,
                    size.z + 0.04,
                )),
            ));
        }
    }

    // Four timing gantries
    let pillar_mesh = meshes.add(Cuboid::new(0.3, 4.6, 0.3));
    let board_mesh = meshes.add(Cuboid::new(7.0, 0.85, 0.4));
    let line_mesh = meshes.add(Cuboid::new(5.0, 0.04, 0.45));
    let chrome_silver = palette.get("chrome_polished");
    let white_mat = palette.get("white_matte");

    for gantry in &blocks.gantries {
        let sign_mat = palette.sign_material(gantry.title, gantry.subtitle, images, materials);
        parent
            .spawn((
                Transform::from_translation(gantry.position)
                    .with_rotation(Quat::from_rotation_y(gantry.yaw)),
                Visibility::default(),
            ))
            .with_children(|g| {
                g.spawn((
                    Mesh3d(board_mesh.clone()),
                    MeshMaterial3d(sign_mat),
                    Transform::from_xyz(0.0, 4.5, 0.0),
                ));
                for px in [-3.5_f32, 3.5] {
                    g.spawn((
                        Mesh3d(pillar_mesh.clone()),
                        MeshMaterial3d(chrome_silver.clone()),
                        Transform::from_xyz(px, 2.3, 0.0),
                    ));
                }
                g.spawn((
                    Mesh3d(line_mesh.clone()),
                    MeshMaterial3d(white_mat.clone()),
                    Transform::from_xyz(0.0, 0.65, 0.0),
                ));
            });
    }
}
