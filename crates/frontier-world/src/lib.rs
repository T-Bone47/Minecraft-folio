use bevy::prelude::*;
use bevy::window::{Window, WindowPlugin};
use bevy_rapier3d::prelude::*;
use wasm_bindgen::prelude::*;

#[derive(Component)]
struct VoxelBeacon;

#[wasm_bindgen]
pub fn mount_world(canvas_id: &str) -> Result<(), JsValue> {
    console_error_panic_hook::set_once();

    let selector = format!("#{canvas_id}");

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.063, 0.067, 0.082)))
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: frontier_data::SITE_IDENTITY.title.to_string(),
                    canvas: Some(selector),
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: false,
                    ..default()
                }),
                ..default()
            }),
            RapierPhysicsPlugin::<NoUserData>::default(),
        ))
        .add_systems(Startup, (setup_campus_spike, mark_world_ready))
        .add_systems(Update, spin_voxel_beacon)
        .run();

    Ok(())
}

fn setup_campus_spike(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Ground floor collider & deepslate slab
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(16.0, 0.4, 16.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.11, 0.13),
            metallic: 0.2,
            perceptual_roughness: 0.85,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.2, 0.0),
        RigidBody::Fixed,
        Collider::cuboid(8.0, 0.2, 8.0),
    ));

    // Chrome-red voxel beacon resting under Rapier gravity
    commands.spawn((
        VoxelBeacon,
        Mesh3d(meshes.add(Cuboid::new(1.2, 1.2, 1.2))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.84, 0.11, 0.21),
            metallic: 0.45,
            perceptual_roughness: 0.4,
            ..default()
        })),
        Transform::from_xyz(0.0, 2.5, 0.0),
        RigidBody::Dynamic,
        Collider::cuboid(0.6, 0.6, 0.6),
    ));

    // Directional key light
    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(6.0, 10.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    let anchor: glam::Vec3 = frontier_core::spawn_anchor().into();
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(anchor.x + 4.5, anchor.y + 3.0, anchor.z - 2.0)
            .looking_at(Vec3::new(0.0, 0.6, 0.0), Vec3::Y),
    ));
}

fn spin_voxel_beacon(time: Res<Time>, mut query: Query<&mut Transform, With<VoxelBeacon>>) {
    let dt = time.delta_secs();
    for mut transform in &mut query {
        transform.rotate_y(dt * 0.9);
    }
}

fn mark_world_ready() {
    if let Some(window) = web_sys::window()
        && let Some(document) = window.document()
        && let Ok(Some(el)) = document.query_selector("[data-testid=\"world-mount-status\"]")
    {
        let _ = el.set_attribute("data-world-ready", "true");
    }
}
