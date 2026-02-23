#![allow(dead_code)]
#![allow(unused_imports)]

mod adapters;
mod application;
mod config;
mod domain;

use adapters::primary::{GameLoopResource, PlayerMarker};
use adapters::secondary::BevyAudioAdapter;
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<GameLoopResource>()
        .insert_resource(BevyAudioAdapter::new())
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                adapters::primary::bevy_systems::process_input,
                adapters::primary::bevy_systems::update_game_state,
                adapters::primary::bevy_systems::update_player_position,
            ),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 5.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        DirectionalLight::default(),
        Transform::default().looking_at(Vec3::new(-0.5, -1.0, -0.5), Vec3::Y),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 2.0, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.6, 0.8),
            ..default()
        })),
        Transform::from_xyz(0.0, 1.0, 0.0),
        PlayerMarker,
    ));

    let ground_size = 100.0;
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(ground_size / 2.0)))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.3, 0.3, 0.3),
            ..default()
        })),
    ));
}
