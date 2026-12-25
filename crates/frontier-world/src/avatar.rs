use crate::textures::MaterialPalette;
use bevy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AvatarPose {
    pub phase: f32,
    pub left_leg: f32,
    pub right_leg: f32,
    pub left_arm: f32,
    pub right_arm: f32,
    pub lean: f32,
    pub bob: f32,
    pub landing: f32,
    pub grounded: bool,
}

pub fn create_avatar_pose() -> AvatarPose {
    AvatarPose {
        phase: 0.0,
        left_leg: 0.0,
        right_leg: 0.0,
        left_arm: 0.0,
        right_arm: 0.0,
        lean: 0.0,
        bob: 0.0,
        landing: 0.0,
        grounded: true,
    }
}

pub fn step_avatar_pose(
    p: &mut AvatarPose,
    dt: f32,
    speed: f32,
    grounded: bool,
    vy: f32,
    interacting: bool,
    reduced: bool,
) -> AvatarPose {
    let clamped_dt = dt.clamp(0.0, 0.1);
    let blend = 1.0 - (-16.0 * clamped_dt).exp();
    if grounded && !p.grounded {
        p.landing = 1.0;
    }
    p.grounded = grounded;
    p.landing = (p.landing - clamped_dt * 6.0).max(0.0);
    p.phase += clamped_dt * if speed > 0.08 { speed * 3.4 } else { 1.8 };
    let swing = p.phase.sin() * (speed * 0.1).min(0.72);
    let leg = if grounded {
        swing
    } else if vy > 0.0 {
        -0.42
    } else {
        -0.18
    };
    p.left_leg += (leg - p.left_leg) * blend;
    p.right_leg += ((if grounded { -swing } else { 0.3 }) - p.right_leg) * blend;
    p.left_arm += ((if interacting {
        -0.9
    } else if grounded {
        -swing * 0.75
    } else {
        0.4
    }) - p.left_arm)
        * blend;
    p.right_arm += ((if interacting {
        -1.1
    } else if grounded {
        swing * 0.75
    } else {
        0.4
    }) - p.right_arm)
        * blend;
    p.lean += ((if grounded {
        (speed * 0.016).min(0.12)
    } else if vy > 0.0 {
        -0.08
    } else {
        0.1
    }) - p.lean)
        * blend;
    p.bob = if reduced {
        0.0
    } else if grounded {
        (if speed > 0.08 {
            p.phase.sin().abs() * 0.018
        } else {
            p.phase.sin() * 0.004
        }) - p.landing * 0.035
    } else {
        0.0
    };
    *p
}

#[derive(Component, Debug, Clone, Copy)]
pub struct AvatarRig {
    pub body: Entity,
    pub head: Entity,
    pub left_leg: Entity,
    pub right_leg: Entity,
    pub left_arm: Entity,
    pub right_arm: Entity,
}

#[derive(Component)]
pub struct AvatarPreviewRoot;

#[derive(Component)]
pub struct AvatarPreviewTurntable;

#[derive(Resource, Debug, Clone, Copy)]
pub struct AvatarOrbitState {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub target_angle: f32,
    pub current_angle: f32,
    pub drag_active: bool,
    pub last_cursor: Option<Vec2>,
}

impl Default for AvatarOrbitState {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.06,
            distance: 4.6,
            target_angle: 0.0,
            current_angle: 0.0,
            drag_active: false,
            last_cursor: None,
        }
    }
}

fn spawn_block(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    palette: &MaterialPalette,
    pos: [f32; 3],
    scale: [f32; 3],
    mat: &str,
    rot_z: f32,
) {
    parent.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(palette.get(mat)),
        Transform::from_xyz(pos[0], pos[1], pos[2])
            .with_rotation(Quat::from_rotation_z(rot_z))
            .with_scale(Vec3::from_array(scale)),
    ));
}

pub struct AvatarSpawnSpec<'a> {
    pub position: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub tablet: bool,
    pub accent_override: Option<&'a str>,
}

pub fn spawn_race_engineer_avatar(
    commands: &mut Commands,
    cube: Handle<Mesh>,
    palette: &MaterialPalette,
    spec: AvatarSpawnSpec<'_>,
) -> (Entity, AvatarRig) {
    let AvatarSpawnSpec {
        position,
        yaw,
        scale,
        tablet,
        accent_override,
    } = spec;
    let accent = accent_override.unwrap_or("chrome_red");
    let mut left_leg = Entity::PLACEHOLDER;
    let mut right_leg = Entity::PLACEHOLDER;
    let mut body = Entity::PLACEHOLDER;
    let mut head = Entity::PLACEHOLDER;
    let mut left_arm = Entity::PLACEHOLDER;
    let mut right_arm = Entity::PLACEHOLDER;

    let root = commands
        .spawn((
            Transform::from_translation(position)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
            Visibility::default(),
        ))
        .with_children(|root| {
            for side in [-1.0_f32, 1.0_f32] {
                let leg = root
                    .spawn((
                        Transform::from_xyz(side * 0.18, 0.86, 0.0),
                        Visibility::default(),
                    ))
                    .with_children(|l| {
                        spawn_block(
                            l,
                            &cube,
                            palette,
                            [0.0, -0.34, 0.0],
                            [0.3, 0.68, 0.32],
                            "engineer_trousers",
                            0.0,
                        );
                        spawn_block(
                            l,
                            &cube,
                            palette,
                            [side * 0.16, -0.27, 0.01],
                            [0.055, 0.23, 0.25],
                            "chrome_graphite",
                            0.0,
                        );
                        spawn_block(
                            l,
                            &cube,
                            palette,
                            [side * 0.193, -0.27, 0.02],
                            [0.013, 0.12, 0.035],
                            accent,
                            0.0,
                        );
                        spawn_block(
                            l,
                            &cube,
                            palette,
                            [0.0, -0.75, 0.055],
                            [0.32, 0.15, 0.46],
                            "chrome_carbon",
                            0.0,
                        );
                        spawn_block(
                            l,
                            &cube,
                            palette,
                            [0.0, -0.825, 0.055],
                            [0.34, 0.055, 0.48],
                            "chrome_brushed",
                            0.0,
                        );
                        spawn_block(
                            l,
                            &cube,
                            palette,
                            [0.0, -0.735, 0.29],
                            [0.12, 0.055, 0.016],
                            accent,
                            0.0,
                        );
                    })
                    .id();
                if side < 0.0 {
                    left_leg = leg;
                } else {
                    right_leg = leg;
                }
            }

            body = root
                .spawn((Transform::from_xyz(0.0, 0.86, 0.0), Visibility::default()))
                .with_children(|b| {
                    spawn_block(
                        b,
                        &cube,
                        palette,
                        [0.0, 0.38, 0.0],
                        [0.66, 0.74, 0.38],
                        "engineer_jacket",
                        0.0,
                    );
                    spawn_block(
                        b,
                        &cube,
                        palette,
                        [0.0, 0.04, 0.0],
                        [0.68, 0.09, 0.4],
                        "chrome_carbon",
                        0.0,
                    );
                    spawn_block(
                        b,
                        &cube,
                        palette,
                        [0.0, 0.38, 0.198],
                        [0.025, 0.68, 0.016],
                        "chrome_graphite",
                        0.0,
                    );
                    spawn_block(
                        b,
                        &cube,
                        palette,
                        [0.0, 0.66, 0.21],
                        [0.045, 0.1, 0.025],
                        "chrome_carbon",
                        0.0,
                    );

                    for side in [-1.0_f32, 1.0_f32] {
                        spawn_block(
                            b,
                            &cube,
                            palette,
                            [side * 0.265, 0.27, 0.2],
                            [0.035, 0.32, 0.018],
                            accent,
                            0.0,
                        );
                        spawn_block(
                            b,
                            &cube,
                            palette,
                            [side * 0.23, 0.45, 0.2],
                            [0.035, 0.16, 0.018],
                            accent,
                            side * 0.65,
                        );
                        spawn_block(
                            b,
                            &cube,
                            palette,
                            [side * 0.26, 0.26, -0.2],
                            [0.038, 0.32, 0.018],
                            accent,
                            0.0,
                        );
                        spawn_block(
                            b,
                            &cube,
                            palette,
                            [side * 0.22, 0.45, -0.2],
                            [0.035, 0.19, 0.018],
                            accent,
                            -side * 0.65,
                        );
                        spawn_block(
                            b,
                            &cube,
                            palette,
                            [side * 0.14, 0.76, 0.0],
                            [0.16, 0.14, 0.38],
                            "engineer_jacket",
                            side * 0.25,
                        );
                        spawn_block(
                            b,
                            &cube,
                            palette,
                            [side * 0.13, 0.77, 0.2],
                            [0.055, 0.12, 0.025],
                            accent,
                            side * 0.25,
                        );
                    }
                    // Chest emblem + hip radio pack
                    spawn_block(
                        b,
                        &cube,
                        palette,
                        [0.135, 0.58, 0.208],
                        [0.033, 0.12, 0.012],
                        "chrome_graphite",
                        -0.45,
                    );
                    spawn_block(
                        b,
                        &cube,
                        palette,
                        [0.19, 0.58, 0.208],
                        [0.033, 0.12, 0.012],
                        accent,
                        -0.45,
                    );
                    spawn_block(
                        b,
                        &cube,
                        palette,
                        [-0.28, 0.05, 0.28],
                        [0.14, 0.23, 0.1],
                        "chrome_graphite",
                        0.0,
                    );
                    spawn_block(
                        b,
                        &cube,
                        palette,
                        [-0.28, 0.23, 0.28],
                        [0.02, 0.15, 0.02],
                        "chrome_carbon",
                        0.0,
                    );

                    for side in [-1.0_f32, 1.0_f32] {
                        let arm = b
                            .spawn((
                                Transform::from_xyz(side * 0.46, 0.68, 0.0),
                                Visibility::default(),
                            ))
                            .with_children(|a| {
                                spawn_block(
                                    a,
                                    &cube,
                                    palette,
                                    [0.0, -0.19, 0.0],
                                    [0.25, 0.4, 0.29],
                                    "engineer_jacket",
                                    0.0,
                                );
                                spawn_block(
                                    a,
                                    &cube,
                                    palette,
                                    [side * 0.132, -0.17, 0.0],
                                    [0.018, 0.34, 0.1],
                                    accent,
                                    0.0,
                                );
                                spawn_block(
                                    a,
                                    &cube,
                                    palette,
                                    [0.0, -0.46, 0.0],
                                    [0.23, 0.16, 0.27],
                                    "engineer_jacket",
                                    0.0,
                                );
                                spawn_block(
                                    a,
                                    &cube,
                                    palette,
                                    [0.0, -0.565, 0.0],
                                    [0.24, 0.06, 0.28],
                                    "chrome_graphite",
                                    0.0,
                                );
                                spawn_block(
                                    a,
                                    &cube,
                                    palette,
                                    [0.0, -0.68, 0.0],
                                    [0.21, 0.18, 0.23],
                                    "engineer_skin",
                                    0.0,
                                );
                                if side < 0.0 {
                                    spawn_block(
                                        a,
                                        &cube,
                                        palette,
                                        [-0.14, -0.55, 0.0],
                                        [0.06, 0.17, 0.2],
                                        "chrome_carbon",
                                        0.0,
                                    );
                                } else if tablet {
                                    spawn_block(
                                        a,
                                        &cube,
                                        palette,
                                        [0.0, -0.7, 0.16],
                                        [0.35, 0.42, 0.04],
                                        "chrome_graphite",
                                        0.0,
                                    );
                                    spawn_block(
                                        a,
                                        &cube,
                                        palette,
                                        [0.0, -0.7, 0.185],
                                        [0.29, 0.35, 0.01],
                                        "monitor_screen",
                                        0.0,
                                    );
                                }
                            })
                            .id();
                        if side < 0.0 {
                            left_arm = arm;
                        } else {
                            right_arm = arm;
                        }
                    }

                    head = b
                        .spawn((Transform::from_xyz(0.0, 0.8, 0.0), Visibility::default()))
                        .with_children(|h| {
                            spawn_block(
                                h,
                                &cube,
                                palette,
                                [0.0, 0.14, 0.0],
                                [0.54, 0.54, 0.5],
                                "engineer_skin",
                                0.0,
                            );
                            for side in [-1.0_f32, 1.0_f32] {
                                spawn_block(
                                    h,
                                    &cube,
                                    palette,
                                    [side * 0.13, 0.16, 0.258],
                                    [0.13, 0.09, 0.014],
                                    "chrome_light",
                                    0.0,
                                );
                                spawn_block(
                                    h,
                                    &cube,
                                    palette,
                                    [side * 0.11, 0.16, 0.268],
                                    [0.055, 0.082, 0.012],
                                    "engineer_hair",
                                    0.0,
                                );
                                spawn_block(
                                    h,
                                    &cube,
                                    palette,
                                    [side * 0.13, 0.24, 0.27],
                                    [0.15, 0.035, 0.025],
                                    "engineer_hair",
                                    side * 0.12,
                                );
                                spawn_block(
                                    h,
                                    &cube,
                                    palette,
                                    [side * 0.27, 0.19, -0.03],
                                    [0.045, 0.42, 0.48],
                                    "engineer_hair",
                                    0.0,
                                );
                                spawn_block(
                                    h,
                                    &cube,
                                    palette,
                                    [side * 0.316, 0.12, 0.01],
                                    [0.1, 0.25, 0.25],
                                    "chrome_carbon",
                                    0.0,
                                );
                                spawn_block(
                                    h,
                                    &cube,
                                    palette,
                                    [side * 0.372, 0.12, 0.01],
                                    [0.018, 0.2, 0.2],
                                    accent,
                                    0.0,
                                );
                            }
                            spawn_block(
                                h,
                                &cube,
                                palette,
                                [0.0, 0.025, 0.268],
                                [0.09, 0.02, 0.016],
                                "engineer_hair",
                                0.0,
                            );
                            spawn_block(
                                h,
                                &cube,
                                palette,
                                [0.0, 0.1, 0.267],
                                [0.055, 0.06, 0.028],
                                "engineer_skin",
                                0.0,
                            );
                            spawn_block(
                                h,
                                &cube,
                                palette,
                                [0.0, 0.425, -0.015],
                                [0.59, 0.12, 0.55],
                                "engineer_hair",
                                0.0,
                            );
                            spawn_block(
                                h,
                                &cube,
                                palette,
                                [0.0, 0.14, -0.26],
                                [0.57, 0.5, 0.04],
                                "engineer_hair",
                                0.0,
                            );
                            for (i, x) in [-2.0_f32, -1.0, 0.0, 1.0, 2.0].iter().enumerate() {
                                let bump = if i % 2 == 1 { 0.045 } else { 0.0 };
                                spawn_block(
                                    h,
                                    &cube,
                                    palette,
                                    [x * 0.105, 0.34 + bump, 0.25],
                                    [0.11, 0.13 + bump, 0.08],
                                    "engineer_hair",
                                    0.0,
                                );
                            }
                            spawn_block(
                                h,
                                &cube,
                                palette,
                                [0.0, 0.505, -0.02],
                                [0.6, 0.04, 0.1],
                                "chrome_graphite",
                                0.0,
                            );
                            spawn_block(
                                h,
                                &cube,
                                palette,
                                [-0.32, -0.015, 0.19],
                                [0.035, 0.035, 0.3],
                                "chrome_graphite",
                                0.0,
                            );
                            spawn_block(
                                h,
                                &cube,
                                palette,
                                [-0.21, -0.015, 0.33],
                                [0.24, 0.035, 0.035],
                                "chrome_carbon",
                                0.0,
                            );
                            spawn_block(
                                h,
                                &cube,
                                palette,
                                [-0.1, -0.015, 0.33],
                                [0.09, 0.055, 0.055],
                                "chrome_carbon",
                                0.0,
                            );
                        })
                        .id();
                })
                .id();
        })
        .id();

    let rig = AvatarRig {
        body,
        head,
        left_leg,
        right_leg,
        left_arm,
        right_arm,
    };
    commands.entity(root).insert(rig);
    (root, rig)
}

pub fn apply_pose_to_rig(
    rig: &AvatarRig,
    pose: &AvatarPose,
    transforms: &mut Query<&mut Transform>,
) {
    if let Ok(mut t) = transforms.get_mut(rig.body) {
        t.translation.y = 0.86 + pose.bob;
        t.rotation = Quat::from_rotation_x(pose.lean);
    }
    if let Ok(mut t) = transforms.get_mut(rig.head) {
        t.rotation = Quat::from_rotation_x(-pose.lean * 0.45);
    }
    if let Ok(mut t) = transforms.get_mut(rig.left_leg) {
        t.rotation = Quat::from_rotation_x(pose.left_leg);
    }
    if let Ok(mut t) = transforms.get_mut(rig.right_leg) {
        t.rotation = Quat::from_rotation_x(pose.right_leg);
    }
    if let Ok(mut t) = transforms.get_mut(rig.left_arm) {
        t.rotation = Quat::from_rotation_x(pose.left_arm);
    }
    if let Ok(mut t) = transforms.get_mut(rig.right_arm) {
        t.rotation = Quat::from_rotation_x(pose.right_arm);
    }
}
