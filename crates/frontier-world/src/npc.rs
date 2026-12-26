use crate::avatar::{AvatarRig, AvatarSpawnSpec, spawn_race_engineer_avatar};
use crate::textures::MaterialPalette;
use bevy::prelude::*;
use frontier_core::npc::{
    NPCKinematicPose, NPCStateInstance, create_initial_pose, initialize_workforce,
    step_npc_workforce, update_npc_pose,
};
use std::collections::BTreeMap;

#[derive(Resource, Debug, Clone)]
pub struct NpcWorkforceState {
    pub instances: BTreeMap<String, NPCStateInstance>,
    pub poses: BTreeMap<String, NPCKinematicPose>,
    pub elapsed: f64,
}

impl Default for NpcWorkforceState {
    fn default() -> Self {
        let instances = initialize_workforce();
        let poses = instances
            .keys()
            .map(|id| (id.clone(), create_initial_pose()))
            .collect();
        Self {
            instances,
            poses,
            elapsed: 0.0,
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct NpcMarker {
    pub id: String,
}

pub fn spawn_campus_npcs(
    commands: &mut Commands,
    campus_root: Entity,
    cube: Handle<Mesh>,
    palette: &MaterialPalette,
    workforce: &NpcWorkforceState,
) {
    let accents = [
        "accent_red",
        "accent_blue",
        "accent_emerald",
        "accent_amber",
        "accent_purple",
        "accent_cyan",
    ];
    for (i, (id, npc)) in workforce.instances.iter().enumerate() {
        let pos = Vec3::new(
            npc.position[0] as f32,
            npc.position[1] as f32,
            npc.position[2] as f32,
        );
        let accent = Some(accents[i % accents.len()]);
        let (entity, _rig) = spawn_race_engineer_avatar(
            commands,
            cube.clone(),
            palette,
            AvatarSpawnSpec {
                position: pos,
                yaw: npc.yaw as f32,
                scale: 0.95,
                tablet: npc.held_prop == "tablet",
                accent_override: accent,
            },
        );
        commands.entity(entity).insert(NpcMarker { id: id.clone() });
        commands.entity(campus_root).add_child(entity);
    }
}

pub fn step_npcs_fixed(
    workforce: &mut NpcWorkforceState,
    dt: f64,
    is_driving: bool,
    player_pos: [f64; 3],
    lap_completed: bool,
) {
    let car_dist = (player_pos[0] - (-12.0)).hypot(player_pos[2] - (-8.0));
    let near_car = car_dist < 5.5;
    let prev_positions: BTreeMap<String, [f64; 3]> = workforce
        .instances
        .iter()
        .map(|(k, v)| (k.clone(), v.position))
        .collect();

    step_npc_workforce(
        &mut workforce.instances,
        dt,
        is_driving,
        near_car,
        player_pos,
        None,
        lap_completed,
        false,
    );
    workforce.elapsed += dt;

    for (id, npc) in &workforce.instances {
        let prev = prev_positions.get(id).copied().unwrap_or(npc.position);
        let speed = (npc.position[0] - prev[0]).hypot(npc.position[2] - prev[2]) / dt.max(0.001);
        let entry = workforce
            .poses
            .entry(id.clone())
            .or_insert_with(create_initial_pose);
        *entry = update_npc_pose(
            *entry,
            dt,
            workforce.elapsed,
            npc.activity,
            speed,
            Some(player_pos),
            npc.position,
            npc.yaw,
        );
    }
}

pub fn apply_npc_transforms_system(
    state: Res<crate::bridge::WorldStateResource>,
    workforce: Res<NpcWorkforceState>,
    npc_query: Query<(Entity, &NpcMarker, &AvatarRig)>,
    mut transforms: Query<&mut Transform>,
) {
    if state.mode == crate::bridge::WorldAppMode::AvatarPreview {
        return;
    }
    apply_npc_transforms(&workforce, &npc_query, &mut transforms);
}

pub fn apply_npc_transforms(
    workforce: &NpcWorkforceState,
    npc_query: &Query<(Entity, &NpcMarker, &AvatarRig)>,
    transforms: &mut Query<&mut Transform>,
) {
    for (root_entity, marker, rig) in npc_query.iter() {
        let Some(npc) = workforce.instances.get(&marker.id) else {
            continue;
        };
        if let Ok(mut rt) = transforms.get_mut(root_entity) {
            rt.translation = Vec3::new(
                npc.position[0] as f32,
                npc.position[1] as f32,
                npc.position[2] as f32,
            );
            rt.rotation = Quat::from_rotation_y(npc.yaw as f32);
        }
        if let Some(pose) = workforce.poses.get(&marker.id) {
            if let Ok(mut t) = transforms.get_mut(rig.body) {
                t.translation.y = 0.86 + pose.torso_bob as f32;
                t.rotation = Quat::from_rotation_x(pose.torso_lean as f32);
            }
            if let Ok(mut t) = transforms.get_mut(rig.head) {
                t.rotation = Quat::from_euler(
                    EulerRot::YXZ,
                    pose.head_yaw as f32,
                    pose.head_pitch as f32,
                    0.0,
                );
            }
            if let Ok(mut t) = transforms.get_mut(rig.left_leg) {
                t.rotation = Quat::from_rotation_x(pose.left_leg_pitch as f32);
            }
            if let Ok(mut t) = transforms.get_mut(rig.right_leg) {
                t.rotation = Quat::from_rotation_x(pose.right_leg_pitch as f32);
            }
            if let Ok(mut t) = transforms.get_mut(rig.left_arm) {
                t.rotation = Quat::from_euler(
                    EulerRot::XYZ,
                    pose.left_arm_pitch as f32,
                    0.0,
                    pose.left_arm_roll as f32,
                );
            }
            if let Ok(mut t) = transforms.get_mut(rig.right_arm) {
                t.rotation = Quat::from_euler(
                    EulerRot::XYZ,
                    pose.right_arm_pitch as f32,
                    0.0,
                    pose.right_arm_roll as f32,
                );
            }
        }
    }
}
