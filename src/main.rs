#![allow(dead_code)]
#![allow(unused_imports)]

mod adapters;
mod application;
mod config;
mod domain;

use adapters::primary::bevy_systems::{
    check_bevy_collisions, despawn_behind_player, process_input, setup_ui, spawn_initial_track,
    spawn_track_segments, update_camera_follow, update_debris, update_jump_visual,
    update_player_position, update_ui, GameAssets, SpawnState,
};
use adapters::primary::{GameLoopResource, PlayerMarker};
use adapters::secondary::BevyAudioAdapter;
use application::{GameLoop, GameLoopState};
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<GameLoopResource>()
        .init_resource::<SpawnState>()
        .insert_resource(BevyAudioAdapter::new())
        .add_systems(Startup, (setup, spawn_initial_track, setup_ui))
        .add_systems(
            Update,
            (
                process_input,
                update_game_state,
                update_player_position,
                update_jump_visual,
                check_bevy_collisions,
                update_debris,
                spawn_track_segments,
                despawn_behind_player,
                update_camera_follow,
                update_ui,
                handle_restart,
            )
                .chain(),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut game_loop: ResMut<GameLoopResource>,
) {
    game_loop.0.start_game();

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
            base_color: Color::srgb(0.2, 0.6, 1.0),
            ..default()
        })),
        Transform::from_xyz(0.0, 1.0, 0.0),
        PlayerMarker,
        Name::new("Player"),
    ));

    let ground_size = 500.0;
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(ground_size / 2.0)))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.3, 0.3, 0.3),
            ..default()
        })),
        Name::new("Ground"),
    ));
}

fn update_game_state(time: Res<Time>, mut game_loop: ResMut<GameLoopResource>) {
    if game_loop.0.state != GameLoopState::Playing {
        return;
    }

    let delta = time.delta_secs();
    game_loop.0.player.update_jump(delta);
    game_loop.0.distance += config::PLAYER_SPEED * delta;

    if game_loop.0.invincibility_timer > 0.0 {
        game_loop.0.invincibility_timer = (game_loop.0.invincibility_timer - delta).max(0.0);
    }
}

fn handle_restart(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut game_loop: ResMut<GameLoopResource>,
    mut spawn_state: ResMut<SpawnState>,
) {
    if keyboard.just_pressed(KeyCode::KeyR) && game_loop.0.state == GameLoopState::GameOver {
        game_loop.0.start_game();
        spawn_state.next_spawn_distance = 0.0;
    }
}
