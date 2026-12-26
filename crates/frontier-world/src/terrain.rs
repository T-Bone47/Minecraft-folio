use crate::bridge::{QualityTier, TimeOfDay};
use crate::textures::MaterialPalette;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use frontier_core::terrain::{
    CAMPUS_HALF_EXTENT, CHUNK_SIZE, ColumnKind, POND, TREE_POSITIONS, can_plant_tree_at,
    chunk_coordinate_for, is_block_exposed, sample_column,
};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockCoord {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

#[derive(Debug, Clone)]
pub struct ChunkData {
    pub key: (i32, i32),
    pub center: Vec2,
    pub grass: Vec<BlockCoord>,
    pub stone: Vec<BlockCoord>,
    pub path: Vec<(i32, f32, i32)>,
    pub log: Vec<BlockCoord>,
    pub leaves: Vec<BlockCoord>,
}

pub fn build_terrain_chunks() -> Vec<ChunkData> {
    let mut by_key: BTreeMap<(i32, i32), ChunkData> = BTreeMap::new();

    fn ensure(map: &mut BTreeMap<(i32, i32), ChunkData>, x: i32, z: i32) -> &mut ChunkData {
        let cx = chunk_coordinate_for(f64::from(x));
        let cz = chunk_coordinate_for(f64::from(z));
        map.entry((cx, cz)).or_insert_with(|| ChunkData {
            key: (cx, cz),
            center: Vec2::new(
                (cx as f32 + 0.5) * CHUNK_SIZE as f32,
                (cz as f32 + 0.5) * CHUNK_SIZE as f32,
            ),
            grass: Vec::new(),
            stone: Vec::new(),
            path: Vec::new(),
            log: Vec::new(),
            leaves: Vec::new(),
        })
    }

    let half = CAMPUS_HALF_EXTENT as i32;
    for x in -half..=half {
        for z in -half..=half {
            let col = sample_column(x, z);
            if col.kind == ColumnKind::Void {
                continue;
            }
            let chunk = ensure(&mut by_key, x, z);
            if col.kind == ColumnKind::Pond {
                chunk.stone.push(BlockCoord {
                    x,
                    y: POND.floor_y,
                    z,
                });
                continue;
            }
            if col.kind == ColumnKind::Path {
                chunk.path.push((x, col.height as f32, z));
            } else {
                chunk.grass.push(BlockCoord {
                    x,
                    y: col.height,
                    z,
                });
            }
            for y in (-1..col.height).rev() {
                if is_block_exposed(x, y, z) {
                    chunk.stone.push(BlockCoord { x, y, z });
                }
            }
        }
    }

    for (tx, tz) in TREE_POSITIONS {
        if !can_plant_tree_at(tx, tz) {
            continue;
        }
        let base_y = sample_column(tx, tz).height;
        let trunk_h = 4;
        let top_y = base_y + trunk_h;
        let chunk = ensure(&mut by_key, tx, tz);
        for h in 0..trunk_h {
            chunk.log.push(BlockCoord {
                x: tx,
                y: base_y + h,
                z: tz,
            });
        }
        for dx in -2_i32..=2 {
            for dz in -2_i32..=2 {
                if dx.abs() == 2 && dz.abs() == 2 {
                    continue;
                }
                chunk.leaves.push(BlockCoord {
                    x: tx + dx,
                    y: top_y - 1,
                    z: tz + dz,
                });
            }
        }
        for dx in -1..=1 {
            for dz in -1..=1 {
                chunk.leaves.push(BlockCoord {
                    x: tx + dx,
                    y: top_y,
                    z: tz + dz,
                });
            }
        }
        for (dx, dz) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            chunk.leaves.push(BlockCoord {
                x: tx + dx,
                y: top_y + 1,
                z: tz + dz,
            });
        }
    }

    by_key.into_values().collect()
}

#[derive(Default)]
pub struct MeshBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl MeshBuilder {
    pub fn push_quad(&mut self, corners: [[f32; 3]; 4], normal: [f32; 3], uvs: [[f32; 2]; 4]) {
        let base = self.positions.len() as u32;
        self.positions.extend_from_slice(&corners);
        self.normals.extend_from_slice(&[normal; 4]);
        self.uvs.extend_from_slice(&uvs);
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    pub fn push_face(&mut self, center: Vec3, half: Vec3, face: usize) {
        let (cx, cy, cz) = (center.x, center.y, center.z);
        let (hx, hy, hz) = (half.x, half.y, half.z);
        let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
        match face {
            0 => self.push_quad(
                [
                    [cx - hx, cy + hy, cz + hz],
                    [cx + hx, cy + hy, cz + hz],
                    [cx + hx, cy + hy, cz - hz],
                    [cx - hx, cy + hy, cz - hz],
                ],
                [0.0, 1.0, 0.0],
                [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            ), // +Y
            1 => self.push_quad(
                [
                    [cx - hx, cy - hy, cz - hz],
                    [cx + hx, cy - hy, cz - hz],
                    [cx + hx, cy - hy, cz + hz],
                    [cx - hx, cy - hy, cz + hz],
                ],
                [0.0, -1.0, 0.0],
                [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            ), // -Y
            2 => self.push_quad(
                [
                    [cx - hx, cy - hy, cz + hz],
                    [cx + hx, cy - hy, cz + hz],
                    [cx + hx, cy + hy, cz + hz],
                    [cx - hx, cy + hy, cz + hz],
                ],
                [0.0, 0.0, 1.0],
                uvs,
            ), // +Z
            3 => self.push_quad(
                [
                    [cx + hx, cy - hy, cz - hz],
                    [cx - hx, cy - hy, cz - hz],
                    [cx - hx, cy + hy, cz - hz],
                    [cx + hx, cy + hy, cz - hz],
                ],
                [0.0, 0.0, -1.0],
                uvs,
            ), // -Z
            4 => self.push_quad(
                [
                    [cx + hx, cy - hy, cz + hz],
                    [cx + hx, cy - hy, cz - hz],
                    [cx + hx, cy + hy, cz - hz],
                    [cx + hx, cy + hy, cz + hz],
                ],
                [1.0, 0.0, 0.0],
                uvs,
            ), // +X
            _ => self.push_quad(
                [
                    [cx - hx, cy - hy, cz - hz],
                    [cx - hx, cy - hy, cz + hz],
                    [cx - hx, cy + hy, cz + hz],
                    [cx - hx, cy + hy, cz - hz],
                ],
                [-1.0, 0.0, 0.0],
                uvs,
            ), // -X
        }
    }

    pub fn push_box(&mut self, cx: f32, cy: f32, cz: f32, hx: f32, hy: f32, hz: f32) {
        let center = Vec3::new(cx, cy, cz);
        let half = Vec3::new(hx, hy, hz);
        for f in 0..6 {
            self.push_face(center, half, f);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    pub fn build(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}

#[derive(Component)]
pub struct TerrainChunkMarker {
    pub center: Vec2,
    pub is_detail: bool,
}

#[derive(Component)]
pub struct SkyCloudGroup;

#[derive(Component)]
pub struct SunKeyLight;

#[derive(Component)]
pub struct BounceFillLight;

#[derive(Component)]
pub struct SkySunBlock;

#[derive(Component)]
pub struct SkyMoonBlock;

#[derive(Component)]
pub struct SkyStarsGroup;

pub const LANTERNS: [(f32, f32); 5] = [
    (-15.0, 6.0),
    (3.0, 12.0),
    (18.0, -10.0),
    (18.0, 8.0),
    (-22.0, -25.0),
];

pub fn spawn_terrain(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    palette: &MaterialPalette,
) {
    let chunks = build_terrain_chunks();
    let mut solid_set: HashSet<(i32, i32, i32)> = HashSet::new();
    for chunk in &chunks {
        for b in &chunk.grass {
            solid_set.insert((b.x, b.y, b.z));
        }
        for b in &chunk.stone {
            solid_set.insert((b.x, b.y, b.z));
        }
        for b in &chunk.log {
            solid_set.insert((b.x, b.y, b.z));
        }
        for &(px, py, pz) in &chunk.path {
            solid_set.insert((px, py as i32, pz));
        }
    }

    let neighbor_offsets = [
        (0, 1, 0),
        (0, -1, 0),
        (0, 0, 1),
        (0, 0, -1),
        (1, 0, 0),
        (-1, 0, 0),
    ];

    let grass_top_mat = palette.get("grass_top");
    let grass_side_mat = palette.get("grass_side");
    let dirt_mat = palette.get("dirt");
    let stone_mat = palette.get("stone");
    let path_mat = palette.get("stone_bricks");
    let log_top_mat = palette.get("oak_log_top");
    let log_side_mat = palette.get("oak_log_side");
    let leaves_mat = palette.get("oak_leaves");

    for chunk in &chunks {
        let mut grass_top = MeshBuilder::default();
        let mut grass_side = MeshBuilder::default();
        let mut grass_bottom = MeshBuilder::default();
        let mut stone_base = MeshBuilder::default();
        let mut stone_detail = MeshBuilder::default();
        let mut path_mb = MeshBuilder::default();
        let mut log_top = MeshBuilder::default();
        let mut log_side = MeshBuilder::default();
        let mut leaves_mb = MeshBuilder::default();

        for b in &chunk.grass {
            for (face, (dx, dy, dz)) in neighbor_offsets.iter().enumerate() {
                if !solid_set.contains(&(b.x + dx, b.y + dy, b.z + dz)) {
                    let target = match face {
                        0 => &mut grass_top,
                        1 => &mut grass_bottom,
                        _ => &mut grass_side,
                    };
                    target.push_face(
                        Vec3::new(b.x as f32, b.y as f32, b.z as f32),
                        Vec3::splat(0.5),
                        face,
                    );
                }
            }
        }
        for b in &chunk.stone {
            let target = if b.y > 0 {
                &mut stone_detail
            } else {
                &mut stone_base
            };
            for (face, (dx, dy, dz)) in neighbor_offsets.iter().enumerate() {
                if !solid_set.contains(&(b.x + dx, b.y + dy, b.z + dz)) {
                    target.push_face(
                        Vec3::new(b.x as f32, b.y as f32, b.z as f32),
                        Vec3::splat(0.5),
                        face,
                    );
                }
            }
        }
        for &(px, py, pz) in &chunk.path {
            for (face, (dx, dy, dz)) in neighbor_offsets.iter().enumerate() {
                if !solid_set.contains(&(px + dx, py as i32 + dy, pz + dz)) {
                    path_mb.push_face(Vec3::new(px as f32, py, pz as f32), Vec3::splat(0.5), face);
                }
            }
        }
        for b in &chunk.log {
            for face in 0..6 {
                let target = if face < 2 {
                    &mut log_top
                } else {
                    &mut log_side
                };
                target.push_face(
                    Vec3::new(b.x as f32, b.y as f32, b.z as f32),
                    Vec3::splat(0.5),
                    face,
                );
            }
        }
        for b in &chunk.leaves {
            leaves_mb.push_box(b.x as f32, b.y as f32, b.z as f32, 0.5, 0.5, 0.5);
        }

        for (mb, mat, is_detail) in [
            (grass_top, grass_top_mat.clone(), false),
            (grass_side, grass_side_mat.clone(), false),
            (grass_bottom, dirt_mat.clone(), false),
            (stone_base, stone_mat.clone(), false),
            // Keep elevated stone pillars paired with grass tops so LOD culling never floats grass blocks.
            (stone_detail, stone_mat.clone(), false),
            (path_mb, path_mat.clone(), true),
            (log_top, log_top_mat.clone(), false),
            (log_side, log_side_mat.clone(), false),
            (leaves_mb, leaves_mat.clone(), false),
        ] {
            if mb.is_empty() {
                continue;
            }
            parent.spawn((
                Mesh3d(meshes.add(mb.build())),
                MeshMaterial3d(mat),
                Transform::default(),
                TerrainChunkMarker {
                    center: chunk.center,
                    is_detail,
                },
            ));
        }
    }

    // Continuous pond surface
    parent.spawn((
        Mesh3d(meshes.add(Cuboid::new(
            (POND.radius * 2.0) as f32,
            0.7,
            (POND.radius * 2.0) as f32,
        ))),
        MeshMaterial3d(palette.get("water")),
        Transform::from_xyz(POND.x as f32, POND.water_top_y as f32 - 0.35, POND.z as f32),
    ));

    // Footpath lanterns
    let post_mesh = meshes.add(Cuboid::new(0.2, 2.0, 0.2));
    let head_mesh = meshes.add(Cuboid::new(0.5, 0.5, 0.5));
    let post_mat = palette.get("chrome_graphite");
    let glow_mat = palette.get("glowstone");
    for (lx, lz) in LANTERNS {
        parent.spawn((
            Mesh3d(post_mesh.clone()),
            MeshMaterial3d(post_mat.clone()),
            Transform::from_xyz(lx, 1.0, lz),
        ));
        parent.spawn((
            Mesh3d(head_mesh.clone()),
            MeshMaterial3d(glow_mat.clone()),
            Transform::from_xyz(lx, 2.2, lz),
        ));
    }
}

pub fn spawn_sky_and_lights(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    quality: QualityTier,
) {
    let q = quality.profile();
    parent.spawn((
        SunKeyLight,
        DirectionalLight {
            color: Color::srgb(1.0, 0.965, 0.886),
            illuminance: 14_500.0,
            shadow_maps_enabled: q.shadows,
            ..default()
        },
        bevy::light::CascadeShadowConfigBuilder {
            maximum_distance: q.terrain_shadow_distance,
            ..default()
        }
        .build(),
        Transform::from_xyz(48.0, 70.0, 34.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    parent.spawn((
        BounceFillLight,
        DirectionalLight {
            color: Color::srgb(0.80, 0.82, 0.84),
            illuminance: 2_800.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-48.0, 24.0, -34.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Sun cube
    let sun_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.98, 0.90),
        emissive: LinearRgba::rgb(2.0, 1.9, 1.5),
        unlit: true,
        ..default()
    });
    parent.spawn((
        SkySunBlock,
        Mesh3d(meshes.add(Cuboid::new(14.0, 14.0, 0.4))),
        MeshMaterial3d(sun_mat),
        Transform::from_xyz(78.0, 86.0, 56.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Moon cube (hidden during day)
    let moon_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.96, 0.98),
        emissive: LinearRgba::rgb(1.2, 1.3, 1.6),
        unlit: true,
        ..default()
    });
    parent.spawn((
        SkyMoonBlock,
        Mesh3d(meshes.add(Cuboid::new(12.0, 12.0, 0.4))),
        MeshMaterial3d(moon_mat),
        Transform::from_xyz(-70.0, 84.0, -50.0).looking_at(Vec3::ZERO, Vec3::Y),
        Visibility::Hidden,
    ));

    // Deterministic starfield (hidden during day)
    let star_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.97, 0.98, 0.99),
        unlit: true,
        ..default()
    });
    let star_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    parent
        .spawn((SkyStarsGroup, Transform::default(), Visibility::Hidden))
        .with_children(|stars| {
            let mut seed: u32 = 1337;
            let mut next = || {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (seed as f32) / (u32::MAX as f32)
            };
            for _ in 0..90 {
                let theta = next() * std::f32::consts::TAU;
                let phi = next() * (std::f32::consts::PI / 2.3);
                let r = 150.0;
                let sz = 0.6 + next() * 0.5;
                stars.spawn((
                    Mesh3d(star_mesh.clone()),
                    MeshMaterial3d(star_mat.clone()),
                    Transform::from_xyz(
                        r * phi.sin() * theta.cos(),
                        r * phi.cos() + 20.0,
                        r * phi.sin() * theta.sin(),
                    )
                    .with_scale(Vec3::splat(sz)),
                ));
            }
        });

    // Voxel clouds
    let cloud_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 1.0, 1.0, 0.88),
        perceptual_roughness: 0.95,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let unit = meshes.add(Cuboid::new(1.0, 1.4, 1.0));
    parent
        .spawn((
            SkyCloudGroup,
            Transform::default(),
            if q.clouds {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
        ))
        .with_children(|clouds| {
            for (cx, cz, count) in [
                (-20.0_f32, -10.0_f32, 6),
                (30.0, 25.0, 8),
                (-15.0, 45.0, 7),
                (40.0, -40.0, 6),
            ] {
                for i in 0..count {
                    let x = cx + ((i % 3) as f32) * 8.0 + ((i as f32) * 3.0).sin() * 4.0;
                    let z = cz + ((i / 3) as f32) * 8.0 + ((i as f32) * 2.0).cos() * 4.0;
                    let y = 44.0 + ((i % 2) as f32) * 0.8;
                    let w = 8.0 + ((i % 3) as f32) * 4.0;
                    let d = 8.0 + ((i % 2) as f32) * 6.0;
                    clouds.spawn((
                        Mesh3d(unit.clone()),
                        MeshMaterial3d(cloud_mat.clone()),
                        Transform::from_xyz(x, y, z).with_scale(Vec3::new(w, 1.0, d)),
                    ));
                }
            }
        });
}

pub fn fog_color_for(time_of_day: TimeOfDay) -> Color {
    match time_of_day {
        TimeOfDay::Day => Color::srgb(0.561, 0.749, 1.0),
        TimeOfDay::Sunset => Color::srgb(0.722, 0.329, 0.165),
        TimeOfDay::Night => Color::srgb(0.027, 0.055, 0.141),
    }
}

pub fn clear_color_for(time_of_day: TimeOfDay) -> Color {
    match time_of_day {
        TimeOfDay::Day => Color::srgb(0.451, 0.663, 1.0),
        TimeOfDay::Sunset => Color::srgb(0.788, 0.337, 0.165),
        TimeOfDay::Night => Color::srgb(0.020, 0.039, 0.094),
    }
}
