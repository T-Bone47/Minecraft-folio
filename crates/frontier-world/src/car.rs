use crate::textures::MaterialPalette;
use bevy::prelude::*;
use frontier_core::drive::{
    DriveInput, DriveLapRecord, DriveState, FIXED_DT, TelemetrySample, generate_reference,
    new_drive, step_drive,
};
use std::f32::consts::FRAC_PI_2;
use std::f64::consts::TAU;

#[derive(Resource, Debug, Clone)]
pub struct DriveSession {
    pub active: bool,
    pub cockpit_mode: bool,
    pub seat_offset: f32,
    pub fov_deg: f32,
    pub state: DriveState,
    pub prev_x: f64,
    pub prev_z: f64,
    pub prev_yaw: f32,
    pub prev_progress: f64,
    pub samples: Vec<TelemetrySample>,
    pub tick: u64,
}

impl Default for DriveSession {
    fn default() -> Self {
        let init = new_drive();
        Self {
            active: false,
            cockpit_mode: false,
            seat_offset: 0.0,
            fov_deg: 68.0,
            prev_x: init.x,
            prev_z: init.z,
            prev_yaw: init.yaw as f32,
            prev_progress: 0.0,
            state: init,
            samples: Vec::new(),
            tick: 0,
        }
    }
}

impl DriveSession {
    pub fn snapshot_prev(&mut self) {
        self.prev_x = self.state.x;
        self.prev_z = self.state.z;
        self.prev_yaw = self.state.yaw as f32;
        self.prev_progress = progress_01(&self.state);
    }

    pub fn start(&mut self) {
        self.active = true;
        self.state = new_drive();
        self.snapshot_prev();
        self.samples.clear();
        self.tick = 0;
    }

    pub fn reset(&mut self) {
        self.state = new_drive();
        self.snapshot_prev();
        self.samples.clear();
        self.tick = 0;
    }

    pub fn stop(&mut self) {
        self.active = false;
    }

    pub fn step_once(&mut self, input: DriveInput) -> (DriveState, bool) {
        self.snapshot_prev();
        let res = step_drive(&self.state, input, Some(FIXED_DT));
        self.state = res.state.clone();
        self.tick += 1;
        if (self.tick.is_multiple_of(6) || self.state.completed) && self.samples.len() < 6000 {
            self.samples.push(res.sample);
        }
        let completed = self.state.completed;
        (res.state, completed)
    }
}

#[derive(Resource, Debug, Clone)]
pub struct GhostTrack {
    pub record: DriveLapRecord,
}

impl Default for GhostTrack {
    fn default() -> Self {
        Self {
            record: generate_reference(),
        }
    }
}

impl GhostTrack {
    pub fn sample_at_progress(&self, progress_01: f64) -> (f64, f64, f64) {
        let samples = &self.record.samples;
        if samples.is_empty() {
            return (-45.0, 0.0, 0.0);
        }
        let target = progress_01.clamp(0.0, 1.0);
        let mut best = samples[0];
        for s in samples {
            if s.lap_progress >= target {
                return (s.x, s.z, s.yaw);
            }
            best = *s;
        }
        (best.x, best.z, best.yaw)
    }
}

#[derive(Component)]
pub struct DriveableCarRoot;

#[derive(Component)]
pub struct GhostCarRoot;

#[derive(Component)]
pub struct CarSteeringWheel;

#[derive(Component)]
pub struct CarFrontWheelPivot;

#[derive(Component)]
pub struct CarSpinWheel;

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

/// Reusable static Chrome Era voxel single-seater F1 car (garage stand display).
pub fn spawn_voxel_f1_chassis(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    palette: &MaterialPalette,
) {
    let carbon = palette.get("chrome_carbon");
    let silver = palette.get("chrome_polished");
    let red = palette.get("chrome_red");
    let tire = palette.get("tire_black");
    let screen = palette.get("monitor_screen");
    let dark = palette.get("dark_void");
    let accent_red = palette.get("accent_red");

    spawn_box(
        parent,
        cube,
        carbon.clone(),
        [0.0, 0.15, 0.0],
        [1.7, 0.1, 4.4],
    );
    // Front wing
    spawn_box(
        parent,
        cube,
        carbon.clone(),
        [0.0, 0.18, 2.3],
        [2.4, 0.08, 0.5],
    );
    spawn_box(
        parent,
        cube,
        red.clone(),
        [0.0, 0.25, 2.22],
        [2.3, 0.06, 0.3],
    );
    spawn_box(
        parent,
        cube,
        silver.clone(),
        [1.2, 0.3, 2.3],
        [0.08, 0.32, 0.55],
    );
    spawn_box(
        parent,
        cube,
        silver.clone(),
        [-1.2, 0.3, 2.3],
        [0.08, 0.32, 0.55],
    );
    // Nosecone
    spawn_box(
        parent,
        cube,
        silver.clone(),
        [0.0, 0.28, 1.85],
        [0.42, 0.2, 0.6],
    );
    spawn_box(
        parent,
        cube,
        silver.clone(),
        [0.0, 0.34, 1.35],
        [0.54, 0.26, 0.7],
    );
    spawn_box(
        parent,
        cube,
        red.clone(),
        [0.0, 0.48, 1.35],
        [0.12, 0.03, 0.65],
    );
    spawn_box(
        parent,
        cube,
        silver.clone(),
        [0.0, 0.42, 0.75],
        [0.68, 0.34, 0.7],
    );
    // Tub & halo
    spawn_box(
        parent,
        cube,
        carbon.clone(),
        [0.0, 0.44, 0.1],
        [0.82, 0.42, 0.8],
    );
    spawn_box(
        parent,
        cube,
        dark.clone(),
        [0.0, 0.55, 0.1],
        [0.52, 0.15, 0.5],
    );
    spawn_box(parent, cube, screen, [0.0, 0.52, 0.32], [0.26, 0.16, 0.05]);
    spawn_box(
        parent,
        cube,
        red.clone(),
        [0.0, 0.64, 0.36],
        [0.08, 0.26, 0.08],
    );
    spawn_box(
        parent,
        cube,
        silver.clone(),
        [0.0, 0.76, 0.1],
        [0.62, 0.08, 0.64],
    );
    // Engine cover & shark fin
    spawn_box(
        parent,
        cube,
        silver.clone(),
        [0.0, 0.76, -0.42],
        [0.42, 0.38, 0.8],
    );
    spawn_box(
        parent,
        cube,
        carbon.clone(),
        [0.0, 0.85, -0.9],
        [0.06, 0.4, 1.2],
    );
    // Sidepods
    for sx in [-0.64_f32, 0.64] {
        spawn_box(
            parent,
            cube,
            silver.clone(),
            [sx, 0.36, -0.2],
            [0.5, 0.36, 1.6],
        );
        spawn_box(
            parent,
            cube,
            dark.clone(),
            [sx, 0.38, 0.58],
            [0.42, 0.28, 0.06],
        );
    }
    // Rear wing
    spawn_box(
        parent,
        cube,
        carbon.clone(),
        [0.0, 0.58, -1.85],
        [1.4, 0.06, 0.3],
    );
    spawn_box(
        parent,
        cube,
        silver.clone(),
        [0.0, 0.92, -1.85],
        [1.65, 0.08, 0.4],
    );
    spawn_box(parent, cube, red, [0.0, 1.02, -1.9], [1.6, 0.05, 0.28]);
    spawn_box(
        parent,
        cube,
        carbon.clone(),
        [0.82, 0.82, -1.85],
        [0.08, 0.58, 0.58],
    );
    spawn_box(
        parent,
        cube,
        carbon,
        [-0.82, 0.82, -1.85],
        [0.08, 0.58, 0.58],
    );
    spawn_box(
        parent,
        cube,
        accent_red,
        [0.0, 0.46, -1.97],
        [0.16, 0.14, 0.06],
    );
    // Wheels
    for (wx, wz, w, d) in [
        (1.12_f32, 1.25_f32, 0.38_f32, 0.68_f32),
        (-1.12, 1.25, 0.38, 0.68),
        (1.15, -1.25, 0.48, 0.74),
        (-1.15, -1.25, 0.48, 0.74),
    ] {
        spawn_box(parent, cube, tire.clone(), [wx, d * 0.5, wz], [w, d, d]);
        let rim_x = if wx > 0.0 { wx + w * 0.5 } else { wx - w * 0.5 };
        spawn_box(
            parent,
            cube,
            silver.clone(),
            [rim_x, d * 0.5, wz],
            [0.04, 0.28, 0.28],
        );
    }
}

pub fn spawn_driveable_and_ghost_cars(
    commands: &mut Commands,
    campus_root: Entity,
    cube: Handle<Mesh>,
    meshes: &mut Assets<Mesh>,
    palette: &MaterialPalette,
) {
    let carbon = palette.get("chrome_carbon");
    let silver = palette.get("chrome_polished");
    let graphite = palette.get("chrome_graphite");
    let red = palette.get("chrome_red");
    let tire = palette.get("tire_black");
    let rim = palette.get("curb_white");
    let dark = palette.get("dark_void");
    let led_green = palette.get("accent_emerald");
    let led_amber = palette.get("accent_amber");
    let led_red = palette.get("accent_red");
    let led_cyan = palette.get("accent_cyan");
    let wheel_front = meshes.add(Cylinder::new(0.38, 0.36));
    let wheel_rear = meshes.add(Cylinder::new(0.44, 0.48));
    let rim_front = meshes.add(Cylinder::new(0.2, 0.38));

    let car = commands
        .spawn((
            DriveableCarRoot,
            Transform::from_xyz(-45.0, 0.58, 0.0),
            Visibility::Hidden,
        ))
        .with_children(|c| {
            // Chassis
            spawn_box(c, &cube, carbon.clone(), [0.0, 0.15, 0.0], [1.7, 0.1, 4.4]);
            spawn_box(c, &cube, carbon.clone(), [0.0, 0.18, 2.3], [2.4, 0.08, 0.5]);
            spawn_box(c, &cube, red.clone(), [0.0, 0.25, 2.22], [2.3, 0.06, 0.3]);
            spawn_box(
                c,
                &cube,
                silver.clone(),
                [1.2, 0.3, 2.3],
                [0.08, 0.32, 0.55],
            );
            spawn_box(
                c,
                &cube,
                silver.clone(),
                [-1.2, 0.3, 2.3],
                [0.08, 0.32, 0.55],
            );
            spawn_box(
                c,
                &cube,
                silver.clone(),
                [0.0, 0.28, 1.85],
                [0.42, 0.2, 0.6],
            );
            spawn_box(
                c,
                &cube,
                silver.clone(),
                [0.0, 0.34, 1.35],
                [0.54, 0.26, 0.7],
            );
            spawn_box(c, &cube, red.clone(), [0.0, 0.48, 1.35], [0.12, 0.02, 0.65]);
            spawn_box(
                c,
                &cube,
                silver.clone(),
                [0.0, 0.42, 0.75],
                [0.68, 0.34, 0.7],
            );
            // Cockpit tub + halo + steering wheel
            spawn_box(
                c,
                &cube,
                carbon.clone(),
                [0.0, 0.32, -0.15],
                [0.74, 0.18, 1.2],
            );
            spawn_box(
                c,
                &cube,
                graphite.clone(),
                [0.0, 0.65, -0.65],
                [0.68, 0.7, 0.16],
            );
            for side in [-1.0_f32, 1.0] {
                spawn_box(
                    c,
                    &cube,
                    carbon.clone(),
                    [side * 0.48, 0.65, -0.1],
                    [0.12, 0.7, 1.5],
                );
                spawn_box(
                    c,
                    &cube,
                    silver.clone(),
                    [side * 0.9, 0.83, 0.7],
                    [0.3, 0.16, 0.16],
                );
                spawn_box(
                    c,
                    &cube,
                    silver.clone(),
                    [side * 0.48, 1.34, -0.1],
                    [0.07, 0.07, 1.6],
                );
            }
            spawn_box(
                c,
                &cube,
                silver.clone(),
                [0.0, 1.34, 0.69],
                [1.02, 0.07, 0.07],
            );
            spawn_box(
                c,
                &cube,
                silver.clone(),
                [0.0, 1.03, 0.69],
                [0.045, 0.62, 0.045],
            );
            c.spawn((
                CarSteeringWheel,
                Transform::from_xyz(0.0, 0.83, 0.32),
                Visibility::default(),
            ))
            .with_children(|sw| {
                spawn_box(
                    sw,
                    &cube,
                    carbon.clone(),
                    [0.0, 0.0, 0.0],
                    [0.64, 0.26, 0.09],
                );
                spawn_box(
                    sw,
                    &cube,
                    graphite.clone(),
                    [-0.37, 0.0, 0.0],
                    [0.12, 0.42, 0.15],
                );
                spawn_box(
                    sw,
                    &cube,
                    graphite.clone(),
                    [0.37, 0.0, 0.0],
                    [0.12, 0.42, 0.15],
                );
                spawn_box(sw, &cube, red.clone(), [0.0, -0.18, 0.0], [0.7, 0.07, 0.09]);
                // Recessed carbon telemetry display + 9-LED RPM shift strip
                spawn_box(
                    sw,
                    &cube,
                    dark.clone(),
                    [0.0, 0.02, -0.055],
                    [0.54, 0.23, 0.02],
                );
                for i in 0..9_usize {
                    let lx = -0.20 + (i as f32) * 0.05;
                    let mat = if i < 3 {
                        led_green.clone()
                    } else if i < 6 {
                        led_amber.clone()
                    } else {
                        led_red.clone()
                    };
                    spawn_box(sw, &cube, mat, [lx, 0.095, -0.068], [0.036, 0.032, 0.012]);
                }
                // Gear/speed/ERS/delta color telemetry bars facing cockpit camera (-Z)
                spawn_box(
                    sw,
                    &cube,
                    led_cyan.clone(),
                    [-0.14, 0.025, -0.068],
                    [0.20, 0.034, 0.012],
                );
                spawn_box(
                    sw,
                    &cube,
                    led_green.clone(),
                    [0.13, 0.025, -0.068],
                    [0.18, 0.034, 0.012],
                );
                spawn_box(
                    sw,
                    &cube,
                    led_amber.clone(),
                    [-0.11, -0.03, -0.068],
                    [0.26, 0.028, 0.012],
                );
                spawn_box(
                    sw,
                    &cube,
                    led_red.clone(),
                    [0.16, -0.03, -0.068],
                    [0.12, 0.028, 0.012],
                );
                spawn_box(
                    sw,
                    &cube,
                    led_cyan,
                    [0.0, -0.072, -0.068],
                    [0.42, 0.018, 0.012],
                );
            });
            // Sidepods & rear wing
            for sx in [-0.72_f32, 0.72] {
                spawn_box(
                    c,
                    &cube,
                    silver.clone(),
                    [sx, 0.38, -0.15],
                    [0.58, 0.36, 1.35],
                );
            }
            spawn_box(
                c,
                &cube,
                carbon.clone(),
                [0.42, 0.7, -2.1],
                [0.08, 0.7, 0.12],
            );
            spawn_box(
                c,
                &cube,
                carbon.clone(),
                [-0.42, 0.7, -2.1],
                [0.08, 0.7, 0.12],
            );
            spawn_box(c, &cube, carbon, [0.0, 1.05, -2.1], [1.9, 0.1, 0.45]);
            spawn_box(c, &cube, red, [0.0, 1.17, -2.16], [1.86, 0.08, 0.28]);
            spawn_box(
                c,
                &cube,
                silver.clone(),
                [0.96, 1.09, -2.1],
                [0.08, 0.42, 0.58],
            );
            spawn_box(c, &cube, silver, [-0.96, 1.09, -2.1], [0.08, 0.42, 0.58]);
            // Front steerable wheels
            for wx in [-1.15_f32, 1.15] {
                c.spawn((
                    CarFrontWheelPivot,
                    Transform::from_xyz(wx, 0.38, 1.45),
                    Visibility::default(),
                ))
                .with_children(|p| {
                    p.spawn((
                        CarSpinWheel,
                        Mesh3d(wheel_front.clone()),
                        MeshMaterial3d(tire.clone()),
                        Transform::from_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                    ));
                    p.spawn((
                        Mesh3d(rim_front.clone()),
                        MeshMaterial3d(rim.clone()),
                        Transform::from_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                    ));
                });
            }
            // Rear driven wheels
            for wx in [-1.25_f32, 1.25] {
                c.spawn((
                    CarSpinWheel,
                    Mesh3d(wheel_rear.clone()),
                    MeshMaterial3d(tire.clone()),
                    Transform::from_xyz(wx, 0.45, -1.5)
                        .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                ));
            }
        })
        .id();
    commands.entity(campus_root).add_child(car);

    // Translucent holographic cyan ghost car
    let ghost_body = palette.get("ghost_body");
    let ghost_accent = palette.get("ghost_accent");
    let ghost = commands
        .spawn((
            GhostCarRoot,
            Transform::from_xyz(-45.0, 0.45, 0.0),
            Visibility::Hidden,
        ))
        .with_children(|g| {
            spawn_box(
                g,
                &cube,
                ghost_body.clone(),
                [0.0, 0.15, 0.0],
                [1.6, 0.1, 4.2],
            );
            spawn_box(g, &cube, ghost_body, [0.0, 0.55, -0.2], [0.9, 0.45, 1.8]);
            spawn_box(
                g,
                &cube,
                ghost_accent.clone(),
                [0.0, 0.18, 2.2],
                [2.3, 0.08, 0.5],
            );
            spawn_box(g, &cube, ghost_accent, [0.0, 0.85, -2.1], [1.8, 0.08, 0.45]);
        })
        .id();
    commands.entity(campus_root).add_child(ghost);
}

pub fn progress_01(state: &DriveState) -> f64 {
    (state.progress / TAU).clamp(0.0, 1.0)
}
