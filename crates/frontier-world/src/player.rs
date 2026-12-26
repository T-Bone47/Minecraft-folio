use crate::avatar::{AvatarPose, create_avatar_pose, step_avatar_pose};
use crate::bridge::{PerspectiveMode, WorldAppMode, WorldStateResource};
use bevy::prelude::*;
use frontier_core::terrain::{
    PLAYER_CLAMP_RADIUS, collides_at, depenetrate, get_terrain_surface_y, resolve_movement,
};

pub const EYE_HEIGHT: f64 = 1.65;
pub const PLAYER_RADIUS: f64 = 0.38;
pub const GRAVITY: f64 = -28.0;
pub const WALK_SPEED: f64 = 4.8;
pub const SPRINT_SPEED: f64 = 7.2;
pub const JUMP_VELOCITY: f64 = 8.4;
pub const THIRD_PERSON_HEIGHT_OFFSET: f32 = 1.7;

#[derive(Component)]
pub struct PlayerAvatarMarker;

#[derive(Resource, Debug, Clone)]
pub struct PlayerAnimState {
    pub pose: AvatarPose,
}

impl Default for PlayerAnimState {
    fn default() -> Self {
        Self {
            pose: create_avatar_pose(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MoveInput {
    pub fwd: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    pub sprint: bool,
    pub jump: bool,
}

pub fn shortest_angle_delta(from: f32, to: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let diff = (to - from).rem_euclid(tau);
    if diff > std::f32::consts::PI {
        diff - tau
    } else {
        diff
    }
}

pub fn lerp_angle(from: f32, to: f32, alpha: f32) -> f32 {
    from + shortest_angle_delta(from, to) * alpha.clamp(0.0, 1.0)
}

/// Applies `Update`-rate mouse look directly to both `yaw` and `prev_yaw` so
/// `FixedUpdate` `overstep_fraction()` interpolation only smooths `FixedUpdate`
/// `touch.look_x` deltas while preserving immediate horizontal mouse response.
pub fn apply_mouse_look(state: &mut WorldStateResource, delta_x: f32, delta_y: f32) {
    let yaw_delta = delta_x * 0.0032;
    state.yaw -= yaw_delta;
    state.prev_yaw -= yaw_delta;
    let max_p = match state.perspective {
        PerspectiveMode::FirstPerson => 82.0_f32.to_radians(),
        PerspectiveMode::ThirdPerson => 65.0_f32.to_radians(),
    };
    let min_p = match state.perspective {
        PerspectiveMode::FirstPerson => -82.0_f32.to_radians(),
        PerspectiveMode::ThirdPerson => -35.0_f32.to_radians(),
    };
    state.pitch = (state.pitch - delta_y * 0.0032).clamp(min_p, max_p);
}

pub fn step_player_locomotion(
    state: &mut WorldStateResource,
    dt: f64,
    input: MoveInput,
) -> Option<&'static str> {
    let MoveInput {
        fwd,
        back,
        left,
        right,
        sprint,
        jump,
    } = input;
    if state.mode != WorldAppMode::Explore || state.gameplay_blocked {
        state.vel_x = 0.0;
        state.vel_z = 0.0;
        state.is_moving = false;
        state.is_sprinting = false;
        if state.gameplay_blocked {
            state.touch = crate::bridge::TouchInputState::default();
        }
        return None;
    }

    state.yaw -= state.touch.look_x;
    let max_pitch = match state.perspective {
        PerspectiveMode::FirstPerson => 82.0_f32.to_radians(),
        PerspectiveMode::ThirdPerson => 65.0_f32.to_radians(),
    };
    let min_pitch = match state.perspective {
        PerspectiveMode::FirstPerson => -82.0_f32.to_radians(),
        PerspectiveMode::ThirdPerson => -35.0_f32.to_radians(),
    };
    state.pitch = (state.pitch - state.touch.look_y).clamp(min_pitch, max_pitch);
    state.touch.look_x = 0.0;
    state.touch.look_y = 0.0;

    let forward = Vec2::new(-state.yaw.sin(), -state.yaw.cos());
    let right_vec = Vec2::new(state.yaw.cos(), -state.yaw.sin());
    let mut move_dir = Vec2::ZERO;
    if fwd || state.touch.forward {
        move_dir += forward;
    }
    if back || state.touch.backward {
        move_dir -= forward;
    }
    if right || state.touch.right {
        move_dir += right_vec;
    }
    if left || state.touch.left {
        move_dir -= right_vec;
    }

    let has_input = move_dir.length_squared() > 1e-6;
    if has_input {
        move_dir = move_dir.normalize();
        let target_avatar_yaw = move_dir.x.atan2(move_dir.y);
        let turn = (target_avatar_yaw - state.avatar_yaw)
            .sin()
            .atan2((target_avatar_yaw - state.avatar_yaw).cos());
        state.avatar_yaw += turn * (1.0 - (-18.0 * dt as f32).exp());
    }

    let sprinting = (sprint || state.touch.sprint) && has_input;
    let speed = if sprinting { SPRINT_SPEED } else { WALK_SPEED };
    let target_vx = f64::from(move_dir.x) * speed;
    let target_vz = f64::from(move_dir.y) * speed;
    state.is_moving = has_input;
    state.is_sprinting = sprinting;

    let accel_rate = if state.grounded { 22.0 } else { 7.0 };
    let accel_factor = 1.0 - (-accel_rate * dt).exp();
    state.vel_x += (target_vx - state.vel_x) * accel_factor;
    state.vel_z += (target_vz - state.vel_z) * accel_factor;

    let mut sfx = None;
    if state.grounded && (jump || state.touch.jump) {
        state.vel_y = JUMP_VELOCITY;
        state.grounded = false;
        sfx = Some("jump");
    } else if !state.grounded {
        state.vel_y += GRAVITY * dt;
    }

    let resolved = resolve_movement(
        state.player_x,
        state.player_z,
        state.vel_x * dt,
        state.vel_z * dt,
        PLAYER_RADIUS,
    );
    let moved = (resolved.x - state.player_x).hypot(resolved.z - state.player_z);
    if moved > 0.001 && state.grounded {
        state.step_distance += moved;
        let interval = if sprinting { 1.55 } else { 1.22 };
        if state.step_distance >= interval {
            state.step_distance = 0.0;
            sfx = Some("step");
        }
    }
    state.player_x = resolved.x;
    state.player_z = resolved.z;

    let dist_center = state.player_x.hypot(state.player_z);
    if dist_center > PLAYER_CLAMP_RADIUS {
        let angle = state.player_z.atan2(state.player_x);
        state.player_x = angle.cos() * PLAYER_CLAMP_RADIUS;
        state.player_z = angle.sin() * PLAYER_CLAMP_RADIUS;
    }

    let ground_y = get_terrain_surface_y(state.player_x, state.player_z);
    state.player_y += state.vel_y * dt;
    if state.player_y <= ground_y {
        state.player_y = ground_y;
        state.vel_y = 0.0;
        state.grounded = true;
    } else {
        state.grounded = false;
    }

    sfx
}

pub fn apply_restored_player_pose(
    state: &mut WorldStateResource,
    x: f64,
    z: f64,
    yaw: f32,
    pitch: f32,
) {
    let freed = depenetrate(x, z, PLAYER_RADIUS);
    let gy = get_terrain_surface_y(freed.x, freed.z);
    state.player_x = freed.x;
    state.player_y = gy;
    state.player_z = freed.z;
    state.yaw = yaw;
    state.pitch = pitch;
    state.avatar_yaw = yaw + std::f32::consts::PI;
    state.snapshot_prev_player();
}

pub fn restore_player_from_session(state: &mut WorldStateResource) {
    if let Some((x, _y, z, yaw, pitch)) = crate::bridge::wasm_bridge::load_player_session() {
        apply_restored_player_pose(state, x, z, yaw, pitch);
    }
}

pub fn resolve_third_person_camera(focus: Vec3, yaw: f32, pitch: f32, nominal_dist: f32) -> Vec3 {
    let dir = Vec3::new(
        yaw.sin() * pitch.cos(),
        pitch.sin(),
        yaw.cos() * pitch.cos(),
    );
    let mut safe_dist = nominal_dist;
    let steps = (nominal_dist / 0.15).ceil().max(1.0) as usize;
    for i in 1..=steps {
        let frac = (i as f32) / (steps as f32);
        let test = focus + dir * (nominal_dist * frac);
        let wall_hit = collides_at(f64::from(test.x), f64::from(test.z), 0.25);
        let ground = get_terrain_surface_y(f64::from(test.x), f64::from(test.z)) as f32 + 0.3;
        if wall_hit || test.y < ground {
            safe_dist = (((i - 1) as f32) / (steps as f32) * nominal_dist - 0.05).max(0.2);
            break;
        }
    }
    let mut out = focus + dir * safe_dist;
    let min_y = get_terrain_surface_y(f64::from(out.x), f64::from(out.z)) as f32 + 0.35;
    if out.y < min_y {
        out.y = min_y;
    }
    out
}

pub fn update_player_avatar_pose(state: &WorldStateResource, anim: &mut PlayerAnimState, dt: f32) {
    let speed = state.vel_x.hypot(state.vel_z) as f32;
    step_avatar_pose(
        &mut anim.pose,
        dt,
        if state.gameplay_blocked { 0.0 } else { speed },
        state.grounded,
        state.vel_y as f32,
        false,
        state.reduced_motion,
    );
}
