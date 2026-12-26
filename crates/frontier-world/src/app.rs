use crate::audio::{AudioTargetState, web_audio};
use crate::avatar::{
    AvatarOrbitState, AvatarPreviewRoot, AvatarPreviewTurntable, AvatarRig, AvatarSpawnSpec,
    apply_pose_to_rig, spawn_race_engineer_avatar,
};
use crate::bridge::{
    InboundCommand, PerspectiveMode, QualityTier, TimeOfDay, WorldAppMode, WorldStateResource,
    take_global_commands, wasm_bridge,
};
use crate::car::{
    CarFrontWheelPivot, CarSpinWheel, CarSteeringWheel, DriveSession, DriveableCarRoot,
    GhostCarRoot, GhostTrack, progress_01, spawn_driveable_and_ghost_cars,
};
use crate::circuit::spawn_circuit;
use crate::drone::{DroneTourState, TOUR_DURATION_SECONDS, sample_drone_tour};
use crate::facilities::{
    CampusStations, FlashingBeacon, GgTraceDot, HoloCoreSpinner, KickableBall, ScanningDish,
    SpinningTurbine, spawn_all_facilities, spawn_rapier_world_colliders,
};
use crate::npc::{
    NpcWorkforceState, apply_npc_transforms_system, spawn_campus_npcs, step_npcs_fixed,
};
use crate::player::{
    EYE_HEIGHT, MoveInput, PlayerAnimState, PlayerAvatarMarker, apply_mouse_look, lerp_angle,
    resolve_third_person_camera, restore_player_from_session, step_player_locomotion,
    update_player_avatar_pose,
};
use crate::raycast::{BlockHighlightRoot, raycast_terrain_block, spawn_block_highlight};
use crate::terrain::{
    SkyCloudGroup, SkyMoonBlock, SkyStarsGroup, SkySunBlock, SunKeyLight, TerrainChunkMarker,
    clear_color_for, fog_color_for, spawn_sky_and_lights, spawn_terrain,
};
use crate::textures::MaterialPalette;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::light::{CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::window::{Window, WindowPlugin, WindowResolution};
use bevy_rapier3d::prelude::*;
use frontier_core::drive::{FIXED_DT, steer_axis};
use frontier_data::FACILITIES;

#[derive(Resource, Debug, Clone, Copy)]
pub struct WorldFixedDt(pub f64);

#[derive(Component)]
pub struct CampusWorldRoot;

#[derive(Component)]
pub struct MainWorldCamera;

#[derive(Resource, Debug, Default)]
pub struct CameraLookSmooth {
    pub ready: bool,
    pub look_target: Vec3,
    pub lod_timer: f32,
    pub anim_time: f32,
    pub pending_lap_complete_npc: bool,
    pub session_save_timer: f32,
}

#[derive(Resource, Debug, Default)]
pub struct AvatarLightsMarker;

#[derive(Component)]
pub struct AvatarLightEntity;

#[derive(Resource, Debug, Clone)]
pub struct StartupConfig {
    pub mode: WorldAppMode,
    pub quality: QualityTier,
}

pub fn build_headless_test_app(quality: QualityTier) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        bevy::asset::AssetPlugin::default(),
        RapierPhysicsPlugin::<NoUserData>::default(),
    ))
    .init_asset::<Mesh>()
    .init_asset::<Image>()
    .init_asset::<StandardMaterial>()
    .insert_resource(ClearColor(clear_color_for(TimeOfDay::Day)))
    .insert_resource(DirectionalLightShadowMap {
        size: quality.profile().shadow_map_size,
    })
    .insert_resource(Time::<Fixed>::from_seconds(FIXED_DT))
    .insert_resource(WorldFixedDt(FIXED_DT))
    .insert_resource(WorldStateResource::new(WorldAppMode::Explore, quality))
    .insert_resource(AudioTargetState::new(true))
    .insert_resource(DriveSession::default())
    .insert_resource(GhostTrack::default())
    .insert_resource(DroneTourState::default())
    .insert_resource(CampusStations::from_canonical())
    .insert_resource(NpcWorkforceState::default())
    .insert_resource(PlayerAnimState::default())
    .insert_resource(AvatarOrbitState::default())
    .insert_resource(CameraLookSmooth::default())
    .insert_resource(StartupConfig {
        mode: WorldAppMode::Explore,
        quality,
    })
    .add_systems(Startup, setup_world_scene)
    .add_systems(FixedUpdate, fixed_simulation_step)
    .add_systems(Update, drain_commands_system);
    app
}

pub fn run_windowed_app(canvas_selector: String, initial_mode: WorldAppMode, quality: QualityTier) {
    let initial_muted = web_audio::read_initial_muted_pref();
    let clear = match initial_mode {
        WorldAppMode::AvatarPreview => Color::srgb(0.090, 0.102, 0.125),
        _ => clear_color_for(TimeOfDay::Day),
    };

    App::new()
        .insert_resource(ClearColor(clear))
        .insert_resource(DirectionalLightShadowMap {
            size: quality.profile().shadow_map_size,
        })
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.76, 0.84, 0.96),
            brightness: 280.0,
            affects_lightmapped_meshes: true,
        })
        .insert_resource(Time::<Fixed>::from_seconds(FIXED_DT))
        .insert_resource(WorldFixedDt(FIXED_DT))
        .insert_resource(WorldStateResource::new(initial_mode, quality))
        .insert_resource(AudioTargetState::new(initial_muted))
        .insert_resource(DriveSession::default())
        .insert_resource(GhostTrack::default())
        .insert_resource(DroneTourState::default())
        .insert_resource(CampusStations::from_canonical())
        .insert_resource(NpcWorkforceState::default())
        .insert_resource(PlayerAnimState::default())
        .insert_resource(AvatarOrbitState::default())
        .insert_resource(CameraLookSmooth::default())
        .insert_resource(StartupConfig {
            mode: initial_mode,
            quality,
        })
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: frontier_data::SITE_IDENTITY.title.to_string(),
                    canvas: Some(canvas_selector),
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: false,
                    resolution: WindowResolution::new(960, 540),
                    ..default()
                }),
                ..default()
            }),
            RapierPhysicsPlugin::<NoUserData>::default(),
        ))
        .add_systems(Startup, (setup_world_scene, spawn_camera_and_restore))
        .add_systems(FixedUpdate, fixed_simulation_step)
        .add_systems(
            Update,
            (
                drain_commands_system,
                handle_keyboard_shortcuts,
                handle_mouse_orbit_and_look,
                update_props_and_atmosphere_animations,
                update_vehicles_and_characters,
                apply_npc_transforms_system,
                update_scene_visibility_and_audio,
                update_camera_and_highlight,
                emit_bridge_telemetry,
            )
                .chain(),
        )
        .run();
}

fn setup_world_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    startup: Res<StartupConfig>,
    workforce: Res<NpcWorkforceState>,
) {
    let mut palette = MaterialPalette::build(&mut images, &mut materials);
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));

    let campus_vis = if startup.mode == WorldAppMode::AvatarPreview {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    let avatar_vis = if startup.mode == WorldAppMode::AvatarPreview {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };

    let campus_root = commands
        .spawn((CampusWorldRoot, Transform::default(), campus_vis))
        .with_children(|root| {
            spawn_sky_and_lights(root, &mut meshes, &mut materials, startup.quality);
            spawn_terrain(root, &mut meshes, &palette);
            spawn_circuit(root, &mut meshes, &mut materials, &mut images, &mut palette);
            spawn_all_facilities(
                root,
                cube.clone(),
                &mut meshes,
                &mut materials,
                &mut images,
                &mut palette,
            );
        })
        .id();

    // HQ Identity avatar statue next to Engineering HQ foyer
    let (hq_avatar, _) = spawn_race_engineer_avatar(
        &mut commands,
        cube.clone(),
        &palette,
        AvatarSpawnSpec {
            position: Vec3::new(-27.5, 0.53, -17.5),
            yaw: 0.15,
            scale: 0.9,
            tablet: true,
            accent_override: None,
        },
    );
    commands.entity(campus_root).add_child(hq_avatar);

    // Player third-person avatar
    let (player_avatar, _) = spawn_race_engineer_avatar(
        &mut commands,
        cube.clone(),
        &palette,
        AvatarSpawnSpec {
            position: Vec3::new(-12.0, 0.5, 4.0),
            yaw: std::f32::consts::PI,
            scale: 1.0,
            tablet: false,
            accent_override: None,
        },
    );
    commands
        .entity(player_avatar)
        .insert((PlayerAvatarMarker, Visibility::Hidden));
    commands.entity(campus_root).add_child(player_avatar);

    // Driveable F1 car + holographic ghost car
    spawn_driveable_and_ghost_cars(
        &mut commands,
        campus_root,
        cube.clone(),
        &mut meshes,
        &palette,
    );

    // Crosshair block highlight wireframe
    let highlight = spawn_block_highlight(&mut commands, &mut meshes, &mut materials);
    commands.entity(campus_root).add_child(highlight);

    // 6 Campus NPCs
    spawn_campus_npcs(
        &mut commands,
        campus_root,
        cube.clone(),
        &palette,
        &workforce,
    );

    // Rapier static colliders synced to canonical FACILITIES collision boxes + doorway cutouts
    spawn_rapier_world_colliders(&mut commands);

    // Standalone /avatar preview studio root
    let turntable = commands
        .spawn((
            AvatarPreviewTurntable,
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    let (preview_avatar, _) = spawn_race_engineer_avatar(
        &mut commands,
        cube,
        &palette,
        AvatarSpawnSpec {
            position: Vec3::ZERO,
            yaw: 0.0,
            scale: 1.0,
            tablet: true,
            accent_override: None,
        },
    );
    commands.entity(turntable).add_child(preview_avatar);

    let studio_root = commands
        .spawn((
            AvatarPreviewRoot,
            Transform::from_xyz(0.0, 500.0, 0.0),
            avatar_vis,
        ))
        .id();
    commands.entity(studio_root).add_child(turntable);

    let key_light = commands
        .spawn((
            AvatarLightEntity,
            DirectionalLight {
                color: Color::WHITE,
                illuminance: 18_000.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(3.0, 5.0, 4.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
        ))
        .id();
    let rim_light = commands
        .spawn((
            AvatarLightEntity,
            DirectionalLight {
                color: Color::srgb(0.85, 0.90, 1.0),
                illuminance: 10_000.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(-3.0, 2.0, -3.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
        ))
        .id();
    commands
        .entity(studio_root)
        .add_children(&[key_light, rim_light]);

    commands.insert_resource(palette);
}

fn spawn_camera_and_restore(mut commands: Commands, mut state: ResMut<WorldStateResource>) {
    if state.mode != WorldAppMode::AvatarPreview {
        restore_player_from_session(&mut state);
    }
    let init_pos = if state.mode == WorldAppMode::AvatarPreview {
        Vec3::new(0.0, 501.3, 4.6)
    } else {
        Vec3::new(
            state.player_x as f32,
            (state.player_y + EYE_HEIGHT) as f32,
            state.player_z as f32,
        )
    };
    let init_look = if state.mode == WorldAppMode::AvatarPreview {
        Vec3::new(0.0, 501.05, 0.0)
    } else {
        Vec3::new(state.player_x as f32, 1.6, -8.0)
    };

    let q = state.quality.profile();
    let fog_end = if state.mode == WorldAppMode::AvatarPreview {
        500.0
    } else {
        q.fog_far
    };
    commands.spawn((
        MainWorldCamera,
        Camera3d::default(),
        Tonemapping::Reinhard,
        DistanceFog {
            color: fog_color_for(state.time_of_day),
            falloff: FogFalloff::Linear {
                start: (fog_end * 0.4).min(55.0),
                end: fog_end,
            },
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: if state.mode == WorldAppMode::AvatarPreview {
                36.0_f32.to_radians()
            } else {
                65.0_f32.to_radians()
            },
            near: 0.05,
            far: 260.0,
            ..default()
        }),
        Transform::from_translation(init_pos).looking_at(init_look, Vec3::Y),
    ));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn drain_commands_system(
    mut state: ResMut<WorldStateResource>,
    mut drive: ResMut<DriveSession>,
    mut drone: ResMut<DroneTourState>,
    mut audio: ResMut<AudioTargetState>,
    mut orbit: ResMut<AvatarOrbitState>,
    mut shadow_map: ResMut<DirectionalLightShadowMap>,
    mut clear_color: ResMut<ClearColor>,
    mut root_vis: ParamSet<(
        Query<&mut Visibility, With<CampusWorldRoot>>,
        Query<&mut Visibility, With<AvatarPreviewRoot>>,
        Query<&mut Visibility, With<SkyCloudGroup>>,
        Query<&mut Visibility, With<SkySunBlock>>,
        Query<&mut Visibility, With<SkyMoonBlock>>,
        Query<&mut Visibility, With<SkyStarsGroup>>,
    )>,
    mut sun_q: Query<(&mut DirectionalLight, &mut CascadeShadowConfig), With<SunKeyLight>>,
    mut fog_q: Query<&mut DistanceFog, With<MainWorldCamera>>,
) {
    let (global_cmds, context_lost) = take_global_commands();
    state.context_lost = context_lost;
    let mut cmds = std::mem::take(&mut state.pending_commands);
    cmds.extend(global_cmds);

    for (idx, cmd) in cmds.iter().cloned().enumerate() {
        match cmd {
            InboundCommand::SetGameplayBlocked(b) => {
                state.gameplay_blocked = b;
                if b {
                    wasm_bridge::exit_pointer_lock();
                    state.touch = crate::bridge::TouchInputState::default();
                    state.vel_x = 0.0;
                    state.vel_z = 0.0;
                    state.is_moving = false;
                    state.is_sprinting = false;
                    drive.state.throttle = 0.0;
                    drive.state.brake = 0.0;
                    audio.stop_driving();
                    web_audio::sync_audio_state(&audio);
                }
            }
            InboundCommand::SetPerspective(p) => {
                if drive.active {
                    drive.cockpit_mode = p == PerspectiveMode::FirstPerson;
                } else {
                    state.perspective = p;
                }
            }
            InboundCommand::TogglePerspective => {
                if drive.active {
                    drive.cockpit_mode = !drive.cockpit_mode;
                } else {
                    state.perspective = match state.perspective {
                        PerspectiveMode::FirstPerson => PerspectiveMode::ThirdPerson,
                        PerspectiveMode::ThirdPerson => PerspectiveMode::FirstPerson,
                    };
                    if state.perspective == PerspectiveMode::ThirdPerson {
                        state.avatar_yaw = state.yaw + std::f32::consts::PI;
                        state.prev_avatar_yaw = state.avatar_yaw;
                    }
                }
                web_audio::play_one_shot(audio.muted, 240.0, 120.0, 0.25, 0.04);
            }
            InboundCommand::SetQuality(q) => {
                state.quality = q;
                let profile = q.profile();
                shadow_map.size = profile.shadow_map_size;
                for (mut light, mut cascade) in &mut sun_q {
                    light.shadow_maps_enabled = profile.shadows;
                    *cascade = CascadeShadowConfigBuilder {
                        maximum_distance: profile.terrain_shadow_distance,
                        ..default()
                    }
                    .build();
                }
                for mut fog in &mut fog_q {
                    let end = if state.mode == WorldAppMode::AvatarPreview {
                        500.0
                    } else {
                        profile.fog_far
                    };
                    fog.falloff = FogFalloff::Linear {
                        start: (end * 0.4).min(55.0),
                        end,
                    };
                }
                for mut v in &mut root_vis.p2() {
                    *v = if profile.clouds {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                }
            }
            InboundCommand::ReturnToSpawn => {
                drive.stop();
                drone.active = false;
                audio.stop_driving();
                state.return_to_spawn();
            }
            InboundCommand::StartDrive => {
                drone.active = false;
                state.mode = WorldAppMode::Driving;
                drive.start();
                web_audio::play_one_shot(audio.muted, 160.0, 540.0, 0.25, 0.35);
            }
            InboundCommand::ResetDrive => {
                drive.reset();
            }
            InboundCommand::ExitDrive => {
                let freed = frontier_core::terrain::depenetrate(
                    drive.state.x * 0.91,
                    drive.state.z * 0.91,
                    0.38,
                );
                state.player_x = freed.x;
                state.player_z = freed.z;
                state.player_y = frontier_core::terrain::get_terrain_surface_y(freed.x, freed.z);
                state.snapshot_prev_player();
                drive.stop();
                audio.stop_driving();
                state.mode = WorldAppMode::Explore;
            }
            InboundCommand::ToggleCockpit => {
                drive.cockpit_mode = !drive.cockpit_mode;
            }
            InboundCommand::SetCockpitCamera(cfg) => {
                if cfg.fov.is_finite() {
                    drive.fov_deg = cfg.fov.clamp(55.0, 85.0);
                }
                if cfg.seat_height.is_finite() {
                    drive.seat_offset = cfg.seat_height.clamp(-0.08, 0.12);
                }
            }
            InboundCommand::StartDroneTour => {
                drive.stop();
                audio.stop_driving();
                state.previous_mode_before_tour = state.mode;
                drone.elapsed = 0.0;
                drone.active = true;
                state.mode = WorldAppMode::DroneTour;
            }
            InboundCommand::StopDroneTour => {
                drone.active = false;
                state.mode = WorldAppMode::Explore;
                state.player_x = 0.0;
                state.player_z = 5.0;
                state.player_y = frontier_core::terrain::get_terrain_surface_y(0.0, 5.0);
                state.snapshot_prev_player();
            }
            InboundCommand::FlyToFacility(id) => {
                if let Some(fac) = FACILITIES.iter().find(|f| f.id == id) {
                    drive.stop();
                    drone.active = false;
                    audio.stop_driving();
                    let freed = frontier_core::terrain::depenetrate(
                        fac.approach_position[0],
                        fac.approach_position[2],
                        0.38,
                    );
                    state.player_x = freed.x;
                    state.player_z = freed.z;
                    state.player_y =
                        frontier_core::terrain::get_terrain_surface_y(freed.x, freed.z);
                    let dx = (fac.approach_look_at[0] - freed.x) as f32;
                    let dz = (fac.approach_look_at[2] - freed.z) as f32;
                    state.yaw = (-dx).atan2(-dz);
                    state.pitch = 0.04;
                    state.avatar_yaw = state.yaw + std::f32::consts::PI;
                    state.snapshot_prev_player();
                    state.active_facility_id = Some(id);
                    state.inspect_target_pos = Vec3::new(
                        fac.camera_position[0] as f32,
                        fac.camera_position[1] as f32,
                        fac.camera_position[2] as f32,
                    );
                    state.inspect_target_look = Vec3::new(
                        fac.camera_target[0] as f32,
                        fac.camera_target[1] as f32,
                        fac.camera_target[2] as f32,
                    );
                    wasm_bridge::exit_pointer_lock();
                    state.mode = WorldAppMode::Inspect;
                }
            }
            InboundCommand::SetAudioMuted(muted) => {
                audio.set_muted(muted);
                web_audio::write_muted_pref(muted);
                web_audio::sync_audio_state(&audio);
            }
            InboundCommand::SetAudioVolume(vol) => {
                audio.set_volume(vol);
                web_audio::sync_audio_state(&audio);
            }
            InboundCommand::SetAvatarAngle(angle) => {
                state.avatar_angle = angle;
                orbit.target_angle = angle;
                orbit.yaw = 0.0;
                orbit.pitch = 0.06;
                orbit.distance = 4.6;
            }
            InboundCommand::SetReducedMotion(r) => state.reduced_motion = r,
            InboundCommand::SetTimeOfDay(tod) => {
                state.time_of_day = tod;
                if state.mode != WorldAppMode::AvatarPreview {
                    clear_color.0 = clear_color_for(tod);
                }
                for mut fog in &mut fog_q {
                    fog.color = fog_color_for(tod);
                }
                let is_night = tod == TimeOfDay::Night;
                for mut v in &mut root_vis.p3() {
                    *v = if is_night {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    };
                }
                for mut v in &mut root_vis.p4() {
                    *v = if is_night {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                }
                for mut v in &mut root_vis.p5() {
                    *v = if is_night {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                }
            }
            InboundCommand::SetTouchInput(t) => state.touch = t,
            InboundCommand::EnterExplore => {
                drive.stop();
                drone.active = false;
                audio.stop_driving();
                state.mode = WorldAppMode::Explore;
            }
            InboundCommand::InteractNearest => {
                if let Some(prompt) = state.station_prompt.clone() {
                    web_audio::play_one_shot(audio.muted, 587.33, 880.0, 0.2, 0.22);
                    wasm_bridge::emit_interact(&prompt);
                }
            }
            InboundCommand::SwitchScene(mode) => {
                state.mode = mode;
                let avatar_mode = mode == WorldAppMode::AvatarPreview;
                if avatar_mode {
                    wasm_bridge::exit_pointer_lock();
                    drive.stop();
                    drone.active = false;
                    audio.stop_driving();
                    clear_color.0 = Color::srgb(0.090, 0.102, 0.125);
                } else {
                    clear_color.0 = clear_color_for(state.time_of_day);
                }
                let q = state.quality.profile();
                for mut fog in &mut fog_q {
                    let end = if avatar_mode { 500.0 } else { q.fog_far };
                    fog.color = fog_color_for(state.time_of_day);
                    fog.falloff = FogFalloff::Linear {
                        start: (end * 0.4).min(55.0),
                        end,
                    };
                }
                for mut v in &mut root_vis.p0() {
                    *v = if avatar_mode {
                        Visibility::Hidden
                    } else {
                        Visibility::Visible
                    };
                }
                for mut v in &mut root_vis.p1() {
                    *v = if avatar_mode {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    };
                }
            }
            InboundCommand::Shutdown => {
                // Keep winit's single global WASM loop alive in an idle parked state so
                // subsequent route re-entries cleanly resume via SwitchScene instead of
                // attempting to re-initialize a second winit event loop.
                let switch_follows = cmds[idx + 1..]
                    .iter()
                    .any(|next| matches!(next, InboundCommand::SwitchScene(_)));
                if !switch_follows {
                    wasm_bridge::detach_webgl_context_listeners();
                }
                state.gameplay_blocked = true;
                state.touch = crate::bridge::TouchInputState::default();
                state.vel_x = 0.0;
                state.vel_z = 0.0;
                drive.stop();
                drone.active = false;
                audio.stop_driving();
                web_audio::sync_audio_state(&audio);
                state.mode = WorldAppMode::Boot;
            }
        }
    }
    wasm_bridge::set_pointer_lock_allowed(
        state.mode == WorldAppMode::Explore && !state.gameplay_blocked && !drive.active,
    );
}

fn handle_keyboard_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<WorldStateResource>,
    mut drive: ResMut<DriveSession>,
    mut balls: Query<&mut KickableBall>,
) {
    if state.gameplay_blocked || state.mode == WorldAppMode::AvatarPreview {
        return;
    }

    if state.mode == WorldAppMode::Inspect {
        if keys.just_pressed(KeyCode::Escape)
            || keys.just_pressed(KeyCode::KeyW)
            || keys.just_pressed(KeyCode::KeyA)
            || keys.just_pressed(KeyCode::KeyS)
            || keys.just_pressed(KeyCode::KeyD)
            || keys.just_pressed(KeyCode::ArrowUp)
            || keys.just_pressed(KeyCode::ArrowDown)
            || keys.just_pressed(KeyCode::ArrowLeft)
            || keys.just_pressed(KeyCode::ArrowRight)
        {
            state.pending_commands.push(InboundCommand::EnterExplore);
        }
        return;
    }

    if state.mode == WorldAppMode::DroneTour {
        if keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Escape) {
            state.pending_commands.push(InboundCommand::StopDroneTour);
        }
        return;
    }

    if drive.active {
        if keys.just_pressed(KeyCode::KeyV) || keys.just_pressed(KeyCode::KeyC) {
            drive.cockpit_mode = !drive.cockpit_mode;
        }
        if keys.just_pressed(KeyCode::KeyR) {
            drive.reset();
        }
        if keys.just_pressed(KeyCode::KeyE) || keys.just_pressed(KeyCode::Escape) {
            state.pending_commands.push(InboundCommand::ExitDrive);
        }
        return;
    }

    if keys.just_pressed(KeyCode::KeyV) {
        state
            .pending_commands
            .push(InboundCommand::TogglePerspective);
    }
    if keys.just_pressed(KeyCode::KeyE) {
        state.pending_commands.push(InboundCommand::InteractNearest);
        // Kick football if near AI/ML pitch
        let dist_ball = (state.player_x - 0.0).hypot(state.player_z - 18.0);
        if dist_ball < 6.0 {
            for mut b in &mut balls {
                b.kicking = true;
                b.elapsed = 0.0;
            }
        }
    }
}

fn handle_mouse_orbit_and_look(
    buttons: Res<ButtonInput<MouseButton>>,
    mut motion_ev: MessageReader<MouseMotion>,
    mut wheel_ev: MessageReader<MouseWheel>,
    mut state: ResMut<WorldStateResource>,
    mut orbit: ResMut<AvatarOrbitState>,
) {
    let mut delta = Vec2::ZERO;
    for ev in motion_ev.read() {
        delta += ev.delta;
    }
    let mut scroll = 0.0_f32;
    for ev in wheel_ev.read() {
        scroll += ev.y;
    }

    if state.mode == WorldAppMode::AvatarPreview {
        if !state.gameplay_blocked {
            if buttons.pressed(MouseButton::Left) {
                orbit.yaw -= delta.x * 0.009;
                orbit.pitch = (orbit.pitch + delta.y * 0.007).clamp(-0.4, 0.8);
            }
            if scroll.abs() > 0.01 {
                orbit.distance = (orbit.distance - scroll * 0.35).clamp(3.0, 6.0);
            }
        }
        return;
    }

    if state.mode == WorldAppMode::Explore && !state.gameplay_blocked {
        if wasm_bridge::is_pointer_locked()
            || buttons.pressed(MouseButton::Left)
            || buttons.pressed(MouseButton::Right)
        {
            apply_mouse_look(&mut state, delta.x, delta.y);
        }
        if scroll.abs() > 0.01 && state.perspective == PerspectiveMode::ThirdPerson {
            state.third_person_dist = (state.third_person_dist - scroll * 0.25).clamp(1.5, 7.0);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn fixed_simulation_step(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut state: ResMut<WorldStateResource>,
    mut drive: ResMut<DriveSession>,
    mut drone: ResMut<DroneTourState>,
    mut audio: ResMut<AudioTargetState>,
    mut workforce: ResMut<NpcWorkforceState>,
    stations: Res<CampusStations>,
    mut smooth: ResMut<CameraLookSmooth>,
) {
    state.tick += 1;

    if state.mode == WorldAppMode::AvatarPreview {
        return;
    }

    let pressed = |code: KeyCode| keys.as_ref().is_some_and(|k| k.pressed(code));

    if drone.active {
        drone.elapsed += FIXED_DT as f32;
        if drone.elapsed >= TOUR_DURATION_SECONDS {
            drone.active = false;
            state.mode = WorldAppMode::Explore;
            state.player_x = 0.0;
            state.player_z = 5.0;
            state.player_y = frontier_core::terrain::get_terrain_surface_y(0.0, 5.0);
            state.snapshot_prev_player();
        }
    } else if drive.active && !state.gameplay_blocked {
        let forward = pressed(KeyCode::KeyW) || pressed(KeyCode::ArrowUp) || state.touch.forward;
        let backward =
            pressed(KeyCode::KeyS) || pressed(KeyCode::ArrowDown) || state.touch.backward;
        let left = pressed(KeyCode::KeyA) || pressed(KeyCode::ArrowLeft) || state.touch.left;
        let right = pressed(KeyCode::KeyD) || pressed(KeyCode::ArrowRight) || state.touch.right;
        let handbrake = pressed(KeyCode::Space) || state.touch.jump;

        let kb_input = frontier_core::drive::DriveInput {
            throttle: if forward {
                1.0
            } else if backward && drive.state.speed <= 0.2 {
                -1.0
            } else {
                0.0
            },
            brake: if handbrake || (backward && drive.state.speed > 0.2) {
                1.0
            } else {
                0.0
            },
            steering: steer_axis(left, right),
        };
        let input = wasm_bridge::poll_lap_driver(&drive.state, kb_input);
        let (sim_state, completed) = drive.step_once(input);
        wasm_bridge::mirror_drive_state(&sim_state);
        state.last_drive_snapshot = sim_state.clone();
        audio.update_driving(sim_state.speed.abs() / 22.0, sim_state.throttle);

        if completed {
            wasm_bridge::emit_lap_complete(&sim_state, drive.samples.len());
            smooth.pending_lap_complete_npc = true;
            let freed =
                frontier_core::terrain::depenetrate(sim_state.x * 0.91, sim_state.z * 0.91, 0.38);
            state.player_x = freed.x;
            state.player_z = freed.z;
            state.player_y = frontier_core::terrain::get_terrain_surface_y(freed.x, freed.z);
            state.snapshot_prev_player();
            drive.stop();
            audio.stop_driving();
            state.mode = WorldAppMode::Explore;
        }
    } else if state.mode == WorldAppMode::Explore {
        state.snapshot_prev_player();
        let fwd = pressed(KeyCode::KeyW) || pressed(KeyCode::ArrowUp);
        let back = pressed(KeyCode::KeyS) || pressed(KeyCode::ArrowDown);
        let left = pressed(KeyCode::KeyA) || pressed(KeyCode::ArrowLeft);
        let right = pressed(KeyCode::KeyD) || pressed(KeyCode::ArrowRight);
        let sprint = pressed(KeyCode::ShiftLeft) || pressed(KeyCode::ShiftRight);
        let jump = pressed(KeyCode::Space);
        if let Some(sfx) = step_player_locomotion(
            &mut state,
            FIXED_DT,
            MoveInput {
                fwd,
                back,
                left,
                right,
                sprint,
                jump,
            },
        ) {
            match sfx {
                "jump" => web_audio::play_one_shot(audio.muted, 240.0, 120.0, 0.25, 0.04),
                "step" => web_audio::play_one_shot(audio.muted, 95.0, 32.0, 0.14, 0.055),
                _ => {}
            }
        }
    }

    audio.update_spatial(state.player_x, state.player_z);
    state.station_prompt = stations.nearest_prompt(state.player_x, state.player_z);

    let lap_flag = smooth.pending_lap_complete_npc;
    smooth.pending_lap_complete_npc = false;
    step_npcs_fixed(
        &mut workforce,
        FIXED_DT,
        drive.active,
        [state.player_x, state.player_y, state.player_z],
        lap_flag,
    );
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_props_and_atmosphere_animations(
    time: Res<Time>,
    mut state: ResMut<WorldStateResource>,
    mut orbit: ResMut<AvatarOrbitState>,
    mut smooth: ResMut<CameraLookSmooth>,
    mut turbines: Query<(&SpinningTurbine, &mut Transform)>,
    mut dishes: Query<(&ScanningDish, &mut Transform), Without<SpinningTurbine>>,
    mut holo: Query<
        &mut Transform,
        (
            With<HoloCoreSpinner>,
            Without<SpinningTurbine>,
            Without<ScanningDish>,
        ),
    >,
    mut gg_dot: Query<
        &mut Transform,
        (
            With<GgTraceDot>,
            Without<SpinningTurbine>,
            Without<ScanningDish>,
            Without<HoloCoreSpinner>,
        ),
    >,
    mut balls: Query<
        (&mut KickableBall, &mut Transform),
        (
            Without<SpinningTurbine>,
            Without<ScanningDish>,
            Without<HoloCoreSpinner>,
            Without<GgTraceDot>,
        ),
    >,
    mut clouds: Query<
        &mut Transform,
        (
            With<SkyCloudGroup>,
            Without<SpinningTurbine>,
            Without<ScanningDish>,
            Without<HoloCoreSpinner>,
            Without<GgTraceDot>,
            Without<KickableBall>,
        ),
    >,
    mut beacons: Query<
        (&mut Transform, &FlashingBeacon),
        (
            Without<SpinningTurbine>,
            Without<ScanningDish>,
            Without<HoloCoreSpinner>,
            Without<GgTraceDot>,
            Without<KickableBall>,
            Without<SkyCloudGroup>,
        ),
    >,
    mut turntable: Query<
        &mut Transform,
        (
            With<AvatarPreviewTurntable>,
            Without<SpinningTurbine>,
            Without<ScanningDish>,
            Without<HoloCoreSpinner>,
            Without<GgTraceDot>,
            Without<KickableBall>,
            Without<SkyCloudGroup>,
            Without<FlashingBeacon>,
        ),
    >,
) {
    let dt = time.delta_secs().min(0.1);
    if dt > 0.0001 {
        let inst_fps = 1.0 / dt;
        state.fps_smooth = state.fps_smooth * 0.9 + inst_fps * 0.1;
        state.frame_time_ms = dt * 1000.0;
    }
    smooth.anim_time += dt;
    let t = smooth.anim_time;

    if state.mode == WorldAppMode::AvatarPreview {
        let blend = if state.reduced_motion {
            1.0
        } else {
            1.0 - (-10.0 * dt).exp()
        };
        orbit.current_angle += (orbit.target_angle - orbit.current_angle) * blend;
        for mut tf in &mut turntable {
            tf.rotation = Quat::from_rotation_y(orbit.current_angle);
        }
        return;
    }

    if !state.reduced_motion {
        for (spin, mut tf) in &mut turbines {
            tf.rotate_z(dt * spin.0);
        }
        for (dish, mut tf) in &mut dishes {
            tf.rotation = Quat::from_rotation_y((t * dish.0).sin() * 0.25);
        }
        for mut tf in &mut holo {
            tf.rotate_y(dt * 0.8);
            tf.rotate_x(dt * 0.4);
            let s = 0.7 * (1.0 + (t * 2.5).sin() * 0.08);
            tf.scale = Vec3::splat(s);
        }
        for mut tf in &mut gg_dot {
            let angle = t * 1.8;
            let r = 0.52 + (t * 4.0).sin() * 0.12;
            tf.translation.x = angle.cos() * r;
            tf.translation.y = 2.6 + angle.sin() * r;
        }
        for (mut tf, _) in &mut beacons {
            let s = 0.55 + 0.15 * (t * 5.0).sin().abs();
            tf.scale = Vec3::splat(s);
        }
        for mut tf in &mut clouds {
            tf.translation.x += dt * 1.2;
            if tf.translation.x > 80.0 {
                tf.translation.x = -80.0;
            }
        }
    }

    for (mut ball, mut tf) in &mut balls {
        if !ball.kicking {
            continue;
        }
        ball.elapsed += dt;
        if ball.elapsed < 0.95 {
            let u = ball.elapsed / 0.95;
            tf.translation.x = 1.6 * u + (u * std::f32::consts::PI).sin() * 0.4;
            tf.translation.y = 0.88 + (u * std::f32::consts::PI).sin() * 2.1;
            tf.translation.z = -6.0 + 4.2 * u;
            tf.rotate_x(0.45);
        } else if ball.elapsed < 3.2 {
            tf.translation = Vec3::new(1.6, 0.99, -1.8);
        } else {
            tf.translation = Vec3::new(0.0, 0.88, -6.0);
            tf.rotation = Quat::IDENTITY;
            ball.kicking = false;
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_vehicles_and_characters(
    time: Res<Time>,
    fixed_time: Res<Time<Fixed>>,
    state: Res<WorldStateResource>,
    drive: Res<DriveSession>,
    ghost: Res<GhostTrack>,
    mut anim: ResMut<PlayerAnimState>,
    mut smooth: ResMut<CameraLookSmooth>,
    mut car_parts: ParamSet<(
        Query<(&mut Transform, &mut Visibility), With<DriveableCarRoot>>,
        Query<(&mut Transform, &mut Visibility), With<GhostCarRoot>>,
        Query<&mut Transform, With<CarSteeringWheel>>,
        Query<&mut Transform, With<CarFrontWheelPivot>>,
        Query<&mut Transform, With<CarSpinWheel>>,
        Query<(&mut Transform, &mut Visibility, &AvatarRig), With<PlayerAvatarMarker>>,
        Query<&mut Transform>,
    )>,
) {
    if state.mode == WorldAppMode::AvatarPreview {
        return;
    }
    let dt = time.delta_secs().min(0.1);
    let alpha = fixed_time.overstep_fraction();
    let t = smooth.anim_time;

    let car_x = drive.prev_x + (drive.state.x - drive.prev_x) * f64::from(alpha);
    let car_z = drive.prev_z + (drive.state.z - drive.prev_z) * f64::from(alpha);
    let car_yaw = lerp_angle(drive.prev_yaw, drive.state.yaw as f32, alpha);

    // Driveable & Ghost car visuals (interpolated between FixedUpdate ticks)
    for (mut tf, mut vis) in &mut car_parts.p0() {
        *vis = if drive.active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        tf.translation = Vec3::new(car_x as f32, 0.58, car_z as f32);
        tf.rotation = Quat::from_rotation_y(car_yaw);
    }
    for (mut tf, mut vis) in &mut car_parts.p1() {
        *vis = if drive.active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let (pgx, pgz, pgyaw) = ghost.sample_at_progress(drive.prev_progress);
        let (cgx, cgz, cgyaw) = ghost.sample_at_progress(progress_01(&drive.state));
        let gx = pgx + (cgx - pgx) * f64::from(alpha);
        let gz = pgz + (cgz - pgz) * f64::from(alpha);
        let gyaw = lerp_angle(pgyaw as f32, cgyaw as f32, alpha);
        let hover = (t * 4.0).sin() * 0.02;
        tf.translation = Vec3::new(gx as f32, 0.45 + hover, gz as f32);
        tf.rotation = Quat::from_rotation_y(gyaw);
    }
    for mut tf in &mut car_parts.p2() {
        tf.rotation = Quat::from_rotation_z((-drive.state.steering * 2.5) as f32);
    }
    for mut tf in &mut car_parts.p3() {
        tf.rotation = Quat::from_rotation_y(drive.state.steering as f32);
    }
    for mut tf in &mut car_parts.p4() {
        tf.rotate_x((drive.state.speed as f32) * dt / 0.38);
    }

    // Player third-person avatar root & joints (interpolated between FixedUpdate ticks)
    update_player_avatar_pose(&state, &mut anim, dt);
    let show_avatar = state.perspective == PerspectiveMode::ThirdPerson
        && !drive.active
        && state.mode == WorldAppMode::Explore;
    let px = state.prev_player_x + (state.player_x - state.prev_player_x) * f64::from(alpha);
    let py = state.prev_player_y + (state.player_y - state.prev_player_y) * f64::from(alpha);
    let pz = state.prev_player_z + (state.player_z - state.prev_player_z) * f64::from(alpha);
    let avatar_yaw = lerp_angle(state.prev_avatar_yaw, state.avatar_yaw, alpha);
    let player_rig_opt = {
        let mut p5 = car_parts.p5();
        let mut rig_found = None;
        for (mut tf, mut vis, rig) in &mut p5 {
            *vis = if show_avatar {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            tf.translation = Vec3::new(px as f32, py as f32, pz as f32);
            tf.rotation = Quat::from_rotation_y(avatar_yaw);
            rig_found = Some(*rig);
        }
        rig_found
    };
    if let Some(rig) = player_rig_opt {
        apply_pose_to_rig(&rig, &anim.pose, &mut car_parts.p6());
    }

    // Periodic session save (tolerant of SecurityError)
    smooth.session_save_timer += dt;
    if smooth.session_save_timer >= 2.0 && state.mode == WorldAppMode::Explore {
        smooth.session_save_timer = 0.0;
        wasm_bridge::save_player_session(
            state.player_x,
            state.player_y,
            state.player_z,
            state.yaw,
            state.pitch,
        );
    }
}

fn update_scene_visibility_and_audio(
    time: Res<Time>,
    state: Res<WorldStateResource>,
    audio: Res<AudioTargetState>,
    mut smooth: ResMut<CameraLookSmooth>,
    cam_q: Query<&Transform, With<MainWorldCamera>>,
    mut chunks: Query<(&TerrainChunkMarker, &mut Visibility)>,
) {
    web_audio::sync_audio_state(&audio);

    // Distance LOD every 0.25s
    smooth.lod_timer += time.delta_secs();
    if smooth.lod_timer >= 0.25
        && state.mode != WorldAppMode::AvatarPreview
        && let Some(cam_tf) = cam_q.iter().next()
    {
        smooth.lod_timer = 0.0;
        let q = state.quality.profile();
        let cam_xz = Vec2::new(cam_tf.translation.x, cam_tf.translation.z);
        for (marker, mut vis) in &mut chunks {
            let d = cam_xz.distance(marker.center);
            *vis = if marker.is_detail && d > q.lod_distance {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_camera_and_highlight(
    time: Res<Time>,
    fixed_time: Res<Time<Fixed>>,
    state: Res<WorldStateResource>,
    drive: Res<DriveSession>,
    drone: Res<DroneTourState>,
    orbit: Res<AvatarOrbitState>,
    mut smooth: ResMut<CameraLookSmooth>,
    mut cam_q: Query<(&mut Transform, &mut Projection), With<MainWorldCamera>>,
    mut hl_q: Query<
        (&mut Transform, &mut Visibility),
        (With<BlockHighlightRoot>, Without<MainWorldCamera>),
    >,
) {
    let dt = time.delta_secs().min(0.1);
    let alpha = fixed_time.overstep_fraction();
    let Some((mut cam_tf, mut proj)) = cam_q.iter_mut().next() else {
        return;
    };

    let (desired_pos, desired_look, desired_fov, instant) = match state.mode {
        WorldAppMode::AvatarPreview => {
            let target = Vec3::new(0.0, 501.05, 0.0);
            let offset = Vec3::new(
                orbit.yaw.sin() * orbit.pitch.cos(),
                orbit.pitch.sin(),
                orbit.yaw.cos() * orbit.pitch.cos(),
            ) * orbit.distance;
            (target + offset, target, 36.0_f32.to_radians(), true)
        }
        WorldAppMode::DroneTour => {
            let s = sample_drone_tour(drone.elapsed);
            (s.pos, s.look_at, 65.0_f32.to_radians(), true)
        }
        WorldAppMode::Driving => {
            let car_x = drive.prev_x + (drive.state.x - drive.prev_x) * f64::from(alpha);
            let car_z = drive.prev_z + (drive.state.z - drive.prev_z) * f64::from(alpha);
            let car_yaw = lerp_angle(drive.prev_yaw, drive.state.yaw as f32, alpha);
            let car_pos = Vec3::new(car_x as f32, 0.58, car_z as f32);
            let car_rot = Quat::from_rotation_y(car_yaw);
            let local_cam = if drive.cockpit_mode {
                Vec3::new(0.0, 1.04 + drive.seat_offset, -0.48)
            } else {
                Vec3::new(0.0, 2.8, -4.8)
            };
            let local_look = if drive.cockpit_mode {
                Vec3::new(0.0, 0.88, 8.0)
            } else {
                Vec3::new(0.0, 1.0, 8.0)
            };
            let fov = if drive.cockpit_mode {
                drive.fov_deg.to_radians()
            } else {
                65.0_f32.to_radians()
            };
            (
                car_pos + car_rot * local_cam,
                car_pos + car_rot * local_look,
                fov,
                drive.cockpit_mode || state.reduced_motion,
            )
        }
        WorldAppMode::Boot => {
            let angle = smooth.anim_time * 0.08;
            let pos = if state.reduced_motion {
                Vec3::new(0.0, 22.0, 28.0)
            } else {
                Vec3::new(
                    angle.sin() * 32.0,
                    19.0 + (smooth.anim_time * 0.05).sin() * 1.5,
                    angle.cos() * 32.0,
                )
            };
            (pos, Vec3::new(0.0, 2.5, 0.0), 65.0_f32.to_radians(), true)
        }
        WorldAppMode::Inspect => (
            state.inspect_target_pos,
            state.inspect_target_look,
            65.0_f32.to_radians(),
            state.reduced_motion,
        ),
        WorldAppMode::Explore => {
            let px =
                state.prev_player_x + (state.player_x - state.prev_player_x) * f64::from(alpha);
            let py =
                state.prev_player_y + (state.player_y - state.prev_player_y) * f64::from(alpha);
            let pz =
                state.prev_player_z + (state.player_z - state.prev_player_z) * f64::from(alpha);
            let yaw = lerp_angle(state.prev_yaw, state.yaw, alpha);
            let eye = Vec3::new(px as f32, (py + EYE_HEIGHT) as f32, pz as f32);
            match state.perspective {
                PerspectiveMode::FirstPerson => {
                    let look_dir = Vec3::new(
                        -yaw.sin() * state.pitch.cos(),
                        state.pitch.sin(),
                        -yaw.cos() * state.pitch.cos(),
                    );
                    (eye, eye + look_dir, 65.0_f32.to_radians(), true)
                }
                PerspectiveMode::ThirdPerson => {
                    let focus = Vec3::new(px as f32, py as f32 + 1.7, pz as f32);
                    let safe_pos = resolve_third_person_camera(
                        focus,
                        yaw,
                        state.pitch,
                        state.third_person_dist,
                    );
                    (
                        safe_pos,
                        focus - Vec3::new(0.0, 0.25, 0.0),
                        65.0_f32.to_radians(),
                        state.reduced_motion,
                    )
                }
            }
        }
    };

    if let Projection::Perspective(ref mut p) = *proj
        && (p.fov - desired_fov).abs() > 1e-4
    {
        p.fov = desired_fov;
    }

    if instant || !smooth.ready {
        cam_tf.translation = desired_pos;
        smooth.look_target = desired_look;
        smooth.ready = true;
    } else {
        let pos_blend = 1.0 - (-12.0 * dt).exp();
        let look_blend = 1.0 - (-8.0 * dt).exp();
        cam_tf.translation = cam_tf.translation.lerp(desired_pos, pos_blend);
        smooth.look_target = smooth.look_target.lerp(desired_look, look_blend);
    }
    cam_tf.look_at(smooth.look_target, Vec3::Y);

    // Block highlight wireframe in first-person explore mode
    let target_block = if state.mode == WorldAppMode::Explore
        && state.perspective == PerspectiveMode::FirstPerson
        && !state.gameplay_blocked
    {
        let dir = (smooth.look_target - cam_tf.translation).normalize_or_zero();
        raycast_terrain_block(cam_tf.translation, dir, 7.0)
    } else {
        None
    };

    for (mut tf, mut vis) in &mut hl_q {
        if let Some(cell) = target_block {
            tf.translation = Vec3::new(cell.x as f32, cell.y as f32, cell.z as f32);
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

fn emit_bridge_telemetry(
    time: Res<Time>,
    mut state: ResMut<WorldStateResource>,
    drive: Res<DriveSession>,
    audio: Res<AudioTargetState>,
    entities: Query<Entity>,
) {
    state.telemetry_timer += time.delta_secs();
    if state.telemetry_timer < 0.1 {
        return;
    }
    state.telemetry_timer = 0.0;
    let entity_count = entities.iter().count() as u32;
    let snap = state.snapshot(
        drive.active,
        &drive.state,
        drive.cockpit_mode,
        &audio,
        entity_count,
    );
    wasm_bridge::emit_telemetry(&snap);
}
