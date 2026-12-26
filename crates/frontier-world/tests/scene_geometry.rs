use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use frontier_core::drive::{FIXED_DT, new_drive, reference_input, step_drive};
use frontier_core::terrain::{COLLISION_BOXES, get_terrain_surface_y, sample_column};
use frontier_core::world_bridge::ActiveFacilityKind;
use frontier_data::FACILITIES;
use frontier_data::facilities::{CollisionBox, Doorway, DoorwayAxis};
use frontier_world::app::{WorldFixedDt, build_headless_test_app};
use frontier_world::audio::{AudioTargetState, generate_pink_noise_samples};
use frontier_world::avatar::{create_avatar_pose, step_avatar_pose};
use frontier_world::bridge::{
    InboundCommand, QualityTier, TouchInputState, WorldAppMode, WorldStateResource,
};
use frontier_world::car::{DriveSession, GhostTrack};
use frontier_world::circuit::build_circuit_blocks;
use frontier_world::drone::{TOUR_DURATION_SECONDS, TOUR_WAYPOINTS, sample_drone_tour};
use frontier_world::facilities::{
    CampusFacilityMarker, CampusStations, collider_segments_from_box, facility_collider_specs,
};
use frontier_world::npc::NpcWorkforceState;
use frontier_world::player::{
    MoveInput, apply_mouse_look, apply_restored_player_pose, lerp_angle, shortest_angle_delta,
    step_player_locomotion,
};
use frontier_world::raycast::raycast_terrain_block;
use frontier_world::terrain::build_terrain_chunks;
use frontier_world::textures::{
    REQUIRED_TEXTURE_KEYS, generate_eafc_card_rgba, generate_eafc_led_rgba, generate_sign_rgba,
    generate_texture_rgba,
};

#[test]
fn terrain_chunks_match_sample_column_and_cull_enclosed_stone() {
    let chunks = build_terrain_chunks();
    assert!(
        !chunks.is_empty(),
        "expected non-empty 16x16 terrain chunks"
    );

    // Verify all 7 facility approach coordinates sit on valid sampled heights
    // and have matching visible blocks inside the built chunks.
    for facility in FACILITIES.iter() {
        let ax = facility.approach_position[0].round() as i32;
        let az = facility.approach_position[2].round() as i32;
        let col = sample_column(ax, az);
        let surface_y =
            get_terrain_surface_y(facility.approach_position[0], facility.approach_position[2]);
        assert!(
            (col.surface_y - surface_y).abs() < 1e-6,
            "facility {} height mismatch",
            facility.id
        );
        let found = chunks.iter().any(|c| {
            c.grass
                .iter()
                .any(|b| b.x == ax && b.z == az && b.y == col.height)
                || c.path.iter().any(|b| b.0 == ax && b.2 == az)
        });
        assert!(
            found,
            "facility {} approach ({ax}, {az}) missing from terrain chunks",
            facility.id
        );
    }

    // Confirm exposure culling actually removes enclosed stone blocks
    let stone_count: usize = chunks.iter().map(|c| c.stone.len()).sum();
    let grass_count: usize = chunks.iter().map(|c| c.grass.len()).sum();
    assert!(
        grass_count > 1000,
        "expected substantial campus grass surface"
    );
    assert!(
        stone_count < grass_count * 2,
        "exposure culling ineffective: stone={stone_count}, grass={grass_count}"
    );
}

#[test]
fn circuit_blocks_cover_oval_track_and_curbs() {
    let circuit = build_circuit_blocks();
    assert!(circuit.road.len() > 500, "expected road tarmac blocks");
    assert!(circuit.curb_red.len() > 100, "expected red curbs");
    assert!(circuit.curb_white.len() > 100, "expected white curbs");
    assert_eq!(circuit.gantries.len(), 4, "expected 4 sector gantries");
}

#[test]
fn rapier_colliders_match_all_seven_facilities_and_doorway_cutouts() {
    let specs = facility_collider_specs();
    assert!(
        specs.len() >= COLLISION_BOXES.len(),
        "expected every canonical CollisionBox to map to >= 1 collider"
    );

    // Every facility pad must have all of its collision boxes represented
    for facility in FACILITIES.iter() {
        for cbox in &facility.collision {
            let cx = (cbox.min_x + cbox.max_x) * 0.5;
            let cz = (cbox.min_z + cbox.max_z) * 0.5;
            let found = specs.iter().any(|s| {
                (f64::from(s.center.x) - cx).abs() < 1e-3
                    && (f64::from(s.center.z) - cz).abs() < 1e-3
            });
            assert!(found, "missing collider for facility {}", facility.id);
        }
    }

    // Doorway cutout on the extra pit-lane wall must split into 2 segments leaving z in [6, 11] open
    let pit_wall = COLLISION_BOXES
        .iter()
        .find(|b| b.doorways.is_some())
        .expect("expected pit-lane wall with doorway");
    let segments = collider_segments_from_box(pit_wall);
    assert_eq!(
        segments.len(),
        2,
        "doorway cutout should split pit wall into 2 solid segments"
    );
    let mid_gap_covered = segments.iter().any(|s| {
        let min_z = s.center.z - s.half_extents.z;
        let max_z = s.center.z + s.half_extents.z;
        8.5 > min_z && 8.5 < max_z
    });
    assert!(!mid_gap_covered, "doorway center z=8.5 must remain open");
}

#[test]
fn drone_tour_spline_visits_all_seven_waypoints_in_42s() {
    assert_eq!(TOUR_WAYPOINTS.len(), 7);
    assert!((TOUR_DURATION_SECONDS - 42.0).abs() < 1e-5);

    // Verify closed-loop start & end align with waypoint 0
    let start = sample_drone_tour(0.0);
    let end = sample_drone_tour(TOUR_DURATION_SECONDS);
    let wp0 = Vec3::from_array(TOUR_WAYPOINTS[0].pos);
    assert!((start.pos - wp0).length() < 0.05);
    assert!((end.pos - wp0).length() < 0.05);

    // Each of the 7 waypoints sits at elapsed = i * (42 / 7)
    for (i, wp) in TOUR_WAYPOINTS.iter().enumerate() {
        let t = (i as f32 / TOUR_WAYPOINTS.len() as f32) * TOUR_DURATION_SECONDS;
        let sample = sample_drone_tour(t);
        let expected_pos = Vec3::from_array(wp.pos);
        let expected_look = Vec3::from_array(wp.look_at);
        assert!(
            (sample.pos - expected_pos).length() < 0.25,
            "waypoint {i} pos drifted: {:?} vs {:?}",
            sample.pos,
            expected_pos
        );
        assert!(
            (sample.look_at - expected_look).length() < 0.25,
            "waypoint {i} look_at drifted: {:?} vs {:?}",
            sample.look_at,
            expected_look
        );
    }
}

#[test]
fn procedural_textures_cover_chrome_era_and_billboards() {
    for key in REQUIRED_TEXTURE_KEYS {
        let tex = generate_texture_rgba(key);
        assert_eq!(tex.width, 16, "{key} width");
        assert_eq!(tex.height, 16, "{key} height");
        assert_eq!(tex.rgba.len(), 16 * 16 * 4, "{key} rgba len");
    }

    let sign = generate_sign_rgba("RACE ENGINEERING", "CHROME ERA");
    assert_eq!((sign.width, sign.height), (512, 128));
    assert_eq!(sign.rgba.len(), 512 * 128 * 4);

    let led = generate_eafc_led_rgba();
    assert_eq!((led.width, led.height), (512, 64));
    assert_eq!(led.rgba.len(), 512 * 64 * 4);

    let card = generate_eafc_card_rgba();
    assert_eq!((card.width, card.height), (256, 384));
    assert_eq!(card.rgba.len(), 256 * 384 * 4);
}

#[test]
fn audio_targets_and_pink_noise_match_spec() {
    let noise = generate_pink_noise_samples(48_000, 2.0);
    assert_eq!(noise.len(), 96_000);
    assert!(noise.iter().all(|s| s.is_finite() && s.abs() < 1.5));

    let mut audio = AudioTargetState::new(true);
    audio.update_driving(1.0, 1.0);
    assert_eq!(
        audio.effective_engine_gain(),
        0.0,
        "muted audio must emit zero gain"
    );

    audio.set_muted(false);
    audio.update_driving(1.0, 1.0);
    assert!(
        (audio.effective_engine_gain() - 0.36).abs() < 1e-6,
        "full throttle unmuted engine gain must hit 0.36, got {}",
        audio.effective_engine_gain()
    );
}

#[test]
fn headless_ecs_app_builds_facilities_rapier_and_completes_f1_lap() {
    let mut app = build_headless_test_app(QualityTier::High);
    app.update();

    // Verify all 7 facility marker entities exist at canonical coordinates
    let world = app.world_mut();
    let mut q = world.query::<(&CampusFacilityMarker, &Transform)>();
    let facilities: Vec<_> = q
        .iter(world)
        .map(|(m, t)| (m.id.clone(), t.translation))
        .collect();
    assert_eq!(facilities.len(), 7, "expected 7 facility entities");
    for fac in FACILITIES.iter() {
        let found = facilities
            .iter()
            .find(|(id, _)| id == &fac.id)
            .expect("facility");
        let expected = Vec3::new(
            fac.coordinates[0] as f32,
            fac.coordinates[1] as f32,
            fac.coordinates[2] as f32,
        );
        assert!(
            (found.1 - expected).length() < 1e-4,
            "facility {} position mismatch",
            fac.id
        );
    }

    // Verify Rapier static colliders exist
    let mut cq = world.query::<(&RigidBody, &Collider)>();
    let collider_count = cq.iter(world).count();
    assert!(
        collider_count >= COLLISION_BOXES.len(),
        "expected >= {} Rapier colliders, got {collider_count}",
        COLLISION_BOXES.len()
    );

    // Verify fixed timestep is 60 Hz (1/60s)
    let fixed_dt = world.resource::<WorldFixedDt>().0;
    assert!((fixed_dt - FIXED_DT).abs() < 1e-9);

    // Verify NPC workforce initialized (6 campus NPCs)
    let npcs = world.resource::<NpcWorkforceState>();
    assert_eq!(npcs.instances.len(), 6, "expected 6 campus NPCs");

    // Verify ghost track matches completed reference lap
    let ghost = world.resource::<GhostTrack>();
    assert!(ghost.record.state.completed);
    assert!(!ghost.record.samples.is_empty());

    // Verify F1 fixed-step completion parity via frontier_core::drive
    let mut sim = new_drive();
    for _ in 0..(60 * 120) {
        if sim.completed {
            break;
        }
        sim = step_drive(&sim, reference_input(&sim), Some(FIXED_DT)).state;
    }
    assert!(sim.completed, "reference lap must complete within 120s");
    assert_eq!(sim.collisions, 0, "reference lap should be clean");

    // Verify perspective toggle does not alter player XYZ
    let before = {
        let s = world.resource::<WorldStateResource>();
        Vec3::new(s.player_x as f32, s.player_y as f32, s.player_z as f32)
    };
    world
        .resource_mut::<WorldStateResource>()
        .pending_commands
        .push(InboundCommand::TogglePerspective);
    app.update();
    let after = {
        let s = app.world().resource::<WorldStateResource>();
        Vec3::new(s.player_x as f32, s.player_y as f32, s.player_z as f32)
    };
    assert!(
        (before - after).length() < 1e-5,
        "perspective toggle moved XYZ"
    );

    // Verify raycast hits ground voxel from above
    let hit = raycast_terrain_block(Vec3::new(-12.0, 5.0, 4.0), Vec3::NEG_Y, 12.0);
    assert_eq!(hit, Some(IVec3::new(-12, 0, 4)));

    // Verify avatar motion solver responds smoothly
    let mut pose = create_avatar_pose();
    step_avatar_pose(&mut pose, 0.05, 4.8, true, 0.0, false, false);
    assert!(pose.left_leg.abs() > 0.0);

    // Verify DriveSession resource exists and starts cleanly
    let drive = app.world().resource::<DriveSession>();
    assert!(!drive.active);
}

#[test]
fn multi_doorway_wall_splits_into_non_overlapping_segments() {
    let wall = CollisionBox {
        min_x: -10.0,
        max_x: -9.0,
        min_z: -20.0,
        max_z: 20.0,
        doorways: Some(vec![
            Doorway {
                axis: DoorwayAxis::Z,
                from: 8.0,
                to: 12.0,
            },
            Doorway {
                axis: DoorwayAxis::Z,
                from: -10.0,
                to: -6.0,
            },
            // Deliberately overlapping second interval to verify merge logic
            Doorway {
                axis: DoorwayAxis::Z,
                from: -8.0,
                to: -4.0,
            },
        ]),
    };

    let segs = collider_segments_from_box(&wall);
    assert_eq!(segs.len(), 3, "expected 3 non-overlapping solid segments");
    let expected = [(-20.0_f32, -10.0_f32), (-4.0, 8.0), (12.0, 20.0)];
    for (seg, (lo, hi)) in segs.iter().zip(expected.iter()) {
        assert!((seg.center.z - seg.half_extents.z - lo).abs() < 1e-4);
        assert!((seg.center.z + seg.half_extents.z - hi).abs() < 1e-4);
    }
    // Both doorway midpoints must stay completely open
    for open_z in [-7.0_f32, -5.0, 10.0] {
        let blocked = segs.iter().any(|s| {
            open_z > s.center.z - s.half_extents.z && open_z < s.center.z + s.half_extents.z
        });
        assert!(!blocked, "doorway at z={open_z} was plugged!");
    }
}

#[test]
fn shortest_angle_interpolation_wraps_smoothly_and_blocks_flush_state() {
    let from = std::f32::consts::TAU - 0.1;
    let to = 0.1;
    let delta = shortest_angle_delta(from, to);
    assert!(
        (delta - 0.2).abs() < 1e-5,
        "expected +0.2 wrap, got {delta}"
    );
    let mid = lerp_angle(from, to, 0.5).rem_euclid(std::f32::consts::TAU);
    assert!(
        mid < 0.05 || mid > std::f32::consts::TAU - 0.05,
        "expected midpoint near 0, got {mid}"
    );

    let mut app = build_headless_test_app(QualityTier::Medium);
    app.update();

    {
        let mut s = app.world_mut().resource_mut::<WorldStateResource>();
        s.touch = TouchInputState {
            forward: true,
            sprint: true,
            ..Default::default()
        };
        s.vel_x = 4.0;
        s.pending_commands
            .push(InboundCommand::SetGameplayBlocked(true));
    }
    app.update();
    {
        let s = app.world().resource::<WorldStateResource>();
        assert!(s.gameplay_blocked);
        assert!(!s.touch.forward && !s.touch.sprint);
        assert_eq!(s.vel_x, 0.0);
        assert_eq!(s.vel_z, 0.0);
    }

    // Verify FlyToFacility transitions into WorldAppMode::Inspect
    app.world_mut()
        .resource_mut::<WorldStateResource>()
        .pending_commands
        .push(InboundCommand::FlyToFacility("garage".to_string()));
    app.update();
    let mode = app.world().resource::<WorldStateResource>().mode;
    assert_eq!(mode, WorldAppMode::Inspect);
}

#[test]
fn mouse_look_stays_immediate_and_teleports_snapshot_prev_state() {
    // 1. Mouse delta.x updates prev_yaw and yaw together so alpha=0.0 shows 100% immediate turn,
    // while FixedUpdate touch.look_x updates only yaw so it interpolates smoothly from 0.0 -> 1.0.
    let mut state = WorldStateResource::new(WorldAppMode::Explore, QualityTier::Medium);
    apply_mouse_look(&mut state, 100.0, 0.0);
    let expected_mouse_yaw = -0.32_f32;
    assert!((state.yaw - expected_mouse_yaw).abs() < 1e-6);
    assert!((state.prev_yaw - expected_mouse_yaw).abs() < 1e-6);
    assert!((lerp_angle(state.prev_yaw, state.yaw, 0.0) - expected_mouse_yaw).abs() < 1e-6);

    state.snapshot_prev_player();
    state.touch.look_x = 0.2;
    step_player_locomotion(&mut state, FIXED_DT, MoveInput::default());
    assert!((lerp_angle(state.prev_yaw, state.yaw, 0.0) - expected_mouse_yaw).abs() < 1e-6);
    assert!((lerp_angle(state.prev_yaw, state.yaw, 0.5) - (expected_mouse_yaw - 0.1)).abs() < 1e-5);
    assert!((lerp_angle(state.prev_yaw, state.yaw, 1.0) - (expected_mouse_yaw - 0.2)).abs() < 1e-5);

    // 2. Restoring player pose snapshots prev_* == curr_* immediately (zero interpolation smear).
    apply_restored_player_pose(&mut state, 4.0, 10.0, 1.25, 0.15);
    assert_eq!(state.prev_player_x, state.player_x);
    assert_eq!(state.prev_player_y, state.player_y);
    assert_eq!(state.prev_player_z, state.player_z);
    assert_eq!(state.prev_yaw, state.yaw);
    assert_eq!(state.prev_avatar_yaw, state.avatar_yaw);
}

#[test]
fn return_to_spawn_places_player_on_garage_approach_lane() {
    let mut state = WorldStateResource::new(WorldAppMode::Explore, QualityTier::Low);
    state.player_x = 18.0;
    state.player_z = 22.0;
    state.yaw = 1.4;
    state.pitch = -0.25;
    state.mode = WorldAppMode::Driving;

    state.return_to_spawn();

    assert!(
        (state.player_x - (-12.0)).abs() < 0.05,
        "expected spawn x near -12.0, got {}",
        state.player_x
    );
    assert!(
        (state.player_z - 4.0).abs() < 0.05,
        "expected spawn z near 4.0, got {}",
        state.player_z
    );
    assert_eq!(state.yaw, 0.0);
    assert_eq!(state.pitch, 0.0);
    assert_eq!(state.mode, WorldAppMode::Explore);
    assert_eq!(state.prev_player_x, state.player_x);
    assert_eq!(state.prev_player_z, state.player_z);
}

#[test]
fn campus_stations_keep_garage_in_range_at_approach_and_interior() {
    let stations = CampusStations::from_canonical();

    let spawn = stations
        .nearest_prompt(-12.0, 7.2)
        .expect("spawn (-12.0, 7.2) facing garage must return prompt");
    assert_eq!(
        spawn.facility,
        ActiveFacilityKind::Garage,
        "spawn looking north into Garage must prompt Garage, not Operations HQ"
    );
    assert!(spawn.in_range);

    let approach = stations
        .nearest_prompt(-12.0, 3.5)
        .expect("garage approach must return prompt");
    assert_eq!(approach.facility, ActiveFacilityKind::Garage);
    assert!(approach.in_range);

    let interior = stations
        .nearest_prompt(-12.0, -4.4)
        .expect("garage interior (-12.0, -4.4) must stay in range");
    assert_eq!(interior.facility, ActiveFacilityKind::Garage);
    assert!(interior.in_range);

    let ops = stations
        .nearest_prompt(-12.0, 11.2)
        .expect("operations approach (-12.0, 11.2) must prompt Operations HQ");
    assert_eq!(ops.facility, ActiveFacilityKind::Operations);
    assert!(ops.in_range);
}

#[test]
fn outer_rim_pythagorean_columns_are_flattened_without_orphan_pillars() {
    for (x, z) in [
        (-48, 20),
        (48, 20),
        (-48, -20),
        (48, -20),
        (-20, 48),
        (20, 48),
        (-20, -48),
        (20, -48),
    ] {
        let col = sample_column(x, z);
        assert_eq!(
            col.height, 0,
            "outer-rim column ({x}, {z}) must be flattened, got height {}",
            col.height
        );
    }
}

#[test]
fn same_frame_shutdown_then_switch_scene_keeps_target_mode_and_strips_pending_shutdown() {
    let mut app = build_headless_test_app(QualityTier::Low);
    app.update();

    {
        let mut s = app.world_mut().resource_mut::<WorldStateResource>();
        s.pending_commands.push(InboundCommand::Shutdown);
        s.pending_commands
            .push(InboundCommand::SwitchScene(WorldAppMode::Explore));
    }
    app.update();
    assert_eq!(
        app.world().resource::<WorldStateResource>().mode,
        WorldAppMode::Explore
    );

    frontier_world::bridge::push_global_command(InboundCommand::Shutdown);
    frontier_world::bridge::push_global_command(InboundCommand::SetQuality(QualityTier::High));
    frontier_world::bridge::strip_pending_shutdown_commands();
    let (cmds, _) = frontier_world::bridge::take_global_commands();
    assert!(
        cmds.iter().all(|c| !matches!(c, InboundCommand::Shutdown)),
        "pending Shutdown must be stripped before pushing SwitchScene"
    );
    assert!(
        cmds.iter()
            .any(|c| matches!(c, InboundCommand::SetQuality(QualityTier::High)))
    );
}
