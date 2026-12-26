use bevy::prelude::*;
use frontier_core::terrain::{ColumnKind, sample_column};

#[derive(Component)]
pub struct BlockHighlightRoot;

pub fn raycast_terrain_block(origin: Vec3, dir: Vec3, max_dist: f32) -> Option<IVec3> {
    let dir_n = dir.normalize_or_zero();
    if dir_n.length_squared() < 1e-6 || max_dist <= 0.0 {
        return None;
    }
    let step = 0.08_f32;
    let mut dist = 0.25_f32;
    while dist <= max_dist {
        let p = origin + dir_n * dist;
        let bx = p.x.round() as i32;
        let bz = p.z.round() as i32;
        let col = sample_column(bx, bz);
        if col.kind != ColumnKind::Void
            && col.kind != ColumnKind::Pond
            && p.y <= col.surface_y as f32
        {
            return Some(IVec3::new(bx, col.height, bz));
        }
        dist += step;
    }
    None
}

pub fn spawn_block_highlight(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Entity {
    let wire_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.96, 0.98),
        emissive: LinearRgba::rgb(0.95, 0.95, 0.95),
        unlit: true,
        ..default()
    });
    let t = 0.025;
    let s = 1.02;
    let h = s * 0.5;
    let edge_x = meshes.add(Cuboid::new(s, t, t));
    let edge_y = meshes.add(Cuboid::new(t, s, t));
    let edge_z = meshes.add(Cuboid::new(t, t, s));

    commands
        .spawn((BlockHighlightRoot, Transform::default(), Visibility::Hidden))
        .with_children(|parent| {
            for sy in [-h, h] {
                for sz in [-h, h] {
                    parent.spawn((
                        Mesh3d(edge_x.clone()),
                        MeshMaterial3d(wire_mat.clone()),
                        Transform::from_xyz(0.0, sy, sz),
                    ));
                }
                for sx in [-h, h] {
                    parent.spawn((
                        Mesh3d(edge_z.clone()),
                        MeshMaterial3d(wire_mat.clone()),
                        Transform::from_xyz(sx, sy, 0.0),
                    ));
                }
            }
            for sx in [-h, h] {
                for sz in [-h, h] {
                    parent.spawn((
                        Mesh3d(edge_y.clone()),
                        MeshMaterial3d(wire_mat.clone()),
                        Transform::from_xyz(sx, 0.0, sz),
                    ));
                }
            }
        })
        .id()
}
